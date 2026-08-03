use crate::state::{Action, DataSource};
use crate::ui::controller::Controller;
use crate::ui::dialogs::error_dialog::ErrorDialog;
use crate::ui::tiles::about::AboutScreen;
use crate::ui::tiles::disassembler::BinaryViewer;
use crate::ui::tiles::memory::MemoryInspector;
use crate::ui::tiles::registers::Registers;
use crate::ui::tiles::{CentralTiles, TilePane};
use dialogs::confirm_dialog::ConfirmDialog;
use dialogs::file_dialog::DsaFileDialog;
use dsa_emulator::EmulatorController;
use dsa_emulator::devices::display::Display;
use dsa_emulator::devices::serial::Serial;
use dsa_formats::binary_dse::DseExecutable;
use egui::{CentralPanel, Panel, Ui};
use egui_tiles::TileId;
use process_manager::ProcessManager;
use std::fs::File;
use std::io::BufReader;
use std::time::Duration;
use tiles::PanelFactory;
use tiles::documentation::Documentation;
use tiles::editor::Editor;
use tiles::io_devices::framebuffer::FrameBufferUi;
use zxq5_egui::context_tree::{ContextTree, NewFileTree};

pub mod appearance;
mod controller;
mod dialogs;
pub mod process_manager;
mod tiles;
mod ui_helpers;

pub struct DamnSimpleUI {
    emulator: EmulatorController,
    central_tiles: CentralTiles,

    controller: Controller,
    confirm_dialog: ConfirmDialog<Action>,
    file_dialog: DsaFileDialog<Action>,
    error_dialog: ErrorDialog,

    tools: Vec<PanelFactory>,

    show_process_manager: bool,
    process_manager: ProcessManager,
    file_tree: ContextTree<Action, NewFileTree>,
}

impl eframe::App for DamnSimpleUI {
    fn ui(&mut self, ui: &mut Ui, frame: &mut eframe::Frame) {
        ui.request_repaint_after(Duration::from_millis(16));

        if let Some(action) = self.confirm_dialog.show(ui) {
            self.perform_action(action);
        }

        if let Some(action) = self.file_dialog.show(ui) {
            self.perform_action(action);
        }

        while let Some(action) = self.process_manager.get_action() {
            self.perform_action(action);
        }

        self.error_dialog.show(ui);

        Panel::top("menu_bar").resizable(false).show(ui, |ui| {
            self.toolbar(ui);
        });

        Panel::top("control_panel").resizable(false).show(ui, |ui| {
            self.controller.ui(ui);
        });

        Panel::left("left_panel").resizable(true).show(ui, |ui| {
            let inner_res = self.file_tree.ui(ui);

            if let Some(event) = inner_res.inner {
                // match event {
                //     ContextTreeEvent::Clicked(node) => self.perform_action(Action::OpenFile(node)),
                //     ContextTreeEvent::ContextAction(action, node) => self.perform_action(action),
                // }
            }
        });

        Panel::bottom("bottom_panel")
            .resizable(true)
            .show(ui, |ui| {
                self.process_manager.ui(ui);
            });

        CentralPanel::default().show(ui, |ui| {
            if let Some(action) = self.central_tiles.ui(ui) {
                self.perform_action(action);
            }
        });
    }
}

impl DamnSimpleUI {
    fn open_or_focus<T: TilePane + 'static>(
        central_tiles: &mut CentralTiles,
        slot: &mut Option<TileId>,
        make_pane: impl FnOnce() -> T,
    ) {
        match slot {
            Some(tile_id) => central_tiles.activate_tab(*tile_id),
            None => *slot = Some(central_tiles.add_tab(make_pane())),
        }
    }

    pub fn new(cc: &eframe::CreationContext, mut emulator: EmulatorController) -> Self {
        appearance::configure_appearance(&cc.egui_ctx);
        let handle = emulator.get_handle().clone();
        Self {
            central_tiles: CentralTiles::new(),
            controller: Controller::new(handle.clone()),
            confirm_dialog: ConfirmDialog::new(),
            file_dialog: DsaFileDialog::new(),
            error_dialog: ErrorDialog::default(),

            tools: vec![
                PanelFactory::register("Memory Inspector", {
                    let handle = handle.clone();
                    move || MemoryInspector::new(handle.clone())
                }),
                PanelFactory::register("Documentation", Documentation::default),
                PanelFactory::register("Display", {
                    let handle = handle.clone();
                    move || Display::new(80, 25, 0x20000, handle.clone())
                }),
                PanelFactory::register("Framebuffer", {
                    let handle = handle.clone();
                    move || FrameBufferUi::new(320, 240, 0x30000, handle.clone())
                }),
                PanelFactory::register("Serial", {
                    let handle = handle.clone();
                    move || Serial::new(0x40000, handle.clone())
                }),
                PanelFactory::register("Registers", {
                    let handle = handle.clone();
                    move || Registers::new(handle.clone())
                }),
            ],
            emulator,
            show_process_manager: true,
            process_manager: ProcessManager::new(),

            file_tree: ContextTree::new(
                NewFileTree::build(&std::env::current_dir().unwrap()),
                |ui, node| match node {
                    NewFileTree::Leaf { filename } => ui
                        .button("Open Binary")
                        .clicked()
                        .then_some(Action::LoadBinary(DataSource::File(filename.clone()))),
                    NewFileTree::Branch { .. } => None,
                },
            ),
        }
    }

    pub fn perform_action(&mut self, action: Action) {
        match action {
            Action::SpawnProcess(spawner) => spawner.run(&mut self.process_manager),
            Action::RequestCloseTab(tile_id) => {
                self.confirm_dialog.open(
                    "Close Tab",
                    "Closing this tab may result in losing unsaved work",
                    Action::CloseTab(tile_id),
                );
            }

            Action::CloseTab(tile_id) => {
                self.central_tiles.close_tab(tile_id);
            }

            Action::Quit => std::process::exit(0),

            // Opens a file (usually constructed by the file dialogue)
            Action::OpenFile(path) => match path.extension().map(|s| s.to_str()).flatten() {
                Some("dsa" | "dsc") => {
                    self.central_tiles.add_tab(Editor::new_open(&path));
                }
                Some("dsb") => {
                    self.central_tiles.add_tab(BinaryViewer::new_open(&path));
                }
                Some("md") => {
                    self.central_tiles.add_tab(Documentation::open(&path));
                }
                Some(f) => {
                    self.perform_action(Action::ShowError(format!(
                        "Unsupported file extension: {}",
                        f
                    )));
                }
                None => {}
            },

            Action::ShowError(err) => {
                self.error_dialog.open(err);
            }

            Action::LoadBinary(DataSource::Data(exe)) => {
                self.emulator.get_handle().when_paused(|emu| unsafe {
                    emu.mem_write(0, &exe);
                });
            }

            Action::LoadBinary(DataSource::File(path)) => {
                if let Some(ext) = path.extension().map(|s| s.to_str()).flatten()
                    && ext == "dsb"
                {
                    let Ok(file) = File::open(path) else {
                        self.perform_action(Action::ShowError("Failed to open file".into()));
                        return;
                    };

                    let Ok(binary) = DseExecutable::read(&mut BufReader::new(file)) else {
                        self.perform_action(Action::ShowError("Failed to read binary".into()));
                        return;
                    };

                    self.emulator.get_handle().when_paused(|emu| unsafe {
                        emu.reset();
                        emu.mem_write(0, &binary.to_memory_image());
                    });
                }
            }

            Action::SaveFile(path, tile) => {
                if let Some(editor) = self.central_tiles.pane_mut::<Editor>(tile) {
                    if let Err(e) = std::fs::write(path, editor.get_buffer().as_bytes()) {
                        self.perform_action(Action::ShowError(e.to_string()))
                    }
                }
            }

            Action::RequestSaveAs(tile) => {
                self.file_dialog
                    .open_save(move |path| Action::SaveFile(path, tile));
            }
        };
    }

    fn toolbar(&mut self, ui: &mut Ui) {
        egui::MenuBar::new().ui(ui, |ui| {
            let save_enabled = self
                .central_tiles
                .active_tile()
                .and_then(|id| self.central_tiles.pane_mut::<Editor>(id))
                .is_some();

            ui.set_height(30.0);
            ui.menu_button("File", |ui| {
                if ui.button("Open").clicked() {
                    self.file_dialog.open_pick(Action::OpenFile);
                }

                if ui.button("Load Binary").clicked() {
                    self.file_dialog
                        .open_pick(|path| Action::LoadBinary(DataSource::File(path)));
                }

                if ui
                    .add_enabled(save_enabled, egui::Button::new("Save"))
                    .clicked()
                {
                    if let Some(active) = self.central_tiles.active_tile() {
                        if let Some(editor) = self.central_tiles.pane_mut::<Editor>(active) {
                            match editor.filename().cloned() {
                                Some(path) => {
                                    std::fs::write(path, editor.get_buffer().as_bytes()).unwrap()
                                }
                                None => self
                                    .file_dialog
                                    .open_save(move |path| Action::SaveFile(path, active)),
                            }
                        }
                    }
                }

                if ui
                    .add_enabled(save_enabled, egui::Button::new("Save As"))
                    .clicked()
                {
                    if let Some(active) = self.central_tiles.active_tile() {
                        if let Some(editor) = self.central_tiles.pane_mut::<Editor>(active) {
                            self.file_dialog
                                .open_save(move |path| Action::SaveFile(path, active))
                        }
                    }
                }

                if ui.button("Exit").clicked() {
                    self.confirm_dialog.open(
                        "Exit",
                        "Exit Application\n(you will lose unsaved work)",
                        Action::Quit,
                    )
                }
            });

            ui.menu_button("Tools", |ui| {
                for PanelFactory(name, constructor) in &self.tools {
                    if ui.button(name).clicked() {
                        self.central_tiles.add_dyn_tab(constructor());
                    }
                }
            });

            ui.menu_button("Help", |ui| {
                if ui.button("About").clicked() {
                    self.central_tiles.add_tab(AboutScreen);
                }
            });
        });
    }
}
