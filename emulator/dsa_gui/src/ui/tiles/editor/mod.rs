use crate::state::Action;
use crate::state::DataSource::Data;
use crate::ui::process_manager::ProcessSpawner;
use crate::ui::tiles::TilePane;
use crate::ui::tiles::editor::syntax::SyntaxFrom;
use assembler::prelude::Assembler;
use dsa_formats::binary_dse::DseExecutable;
use dsa_tasks::TraceableProcess;
use egui::{Color32, Key, Ui, Widget};
use egui_code_editor::{CodeEditor, Completer, Syntax};
use egui_tiles::TileId;
use std::any::Any;
use std::fs::File;
use std::path::{Path, PathBuf};
use theme::THEME;
use zxq5_egui::buttons::PaddedWidget;

mod syntax;
mod theme;

pub struct Editor {
    buffer: String,
    filename: Option<PathBuf>,
    editor: CodeEditor,
    syntax: Syntax,
    completer: Completer,
}

impl Default for Editor {
    fn default() -> Self {
        Self {
            buffer: String::new(),
            filename: None,
            editor: CodeEditor::default()
                .with_fontsize(12.0)
                .with_theme(THEME)
                .with_numlines(true),
            syntax: Syntax::default(),
            completer: Completer::default().with_auto_indent().with_user_words(),
        }
    }
}

impl Editor {
    pub fn new_open(path: &Path) -> Self {
        let syntax = Syntax::from_file(path).unwrap_or(syntax::dsa());
        Self {
            buffer: std::fs::read_to_string(path).unwrap(),
            filename: Some(path.to_path_buf()),
            syntax: syntax.clone(),
            completer: Completer::new_with_syntax(&syntax)
                .with_auto_indent()
                .with_user_words(),
            ..Default::default()
        }
    }

    pub fn filename_mut(&mut self) -> &mut Option<PathBuf> {
        &mut self.filename
    }

    pub fn filename(&self) -> Option<&PathBuf> {
        self.filename.as_ref()
    }

    pub fn get_buffer(&mut self) -> &mut String {
        &mut self.buffer
    }

    pub fn get_build_command(filename: PathBuf) -> impl TraceableProcess {
        match filename.extension().unwrap().to_str().unwrap() {
            "dsa" => Assembler::new(filename),
            _ => todo!(),
        }
    }

    pub fn create_build_action(
        &self,
        filename: PathBuf,
        on_complete: impl FnOnce(DseExecutable) -> Action + Send + 'static,
    ) -> Action {
        ProcessSpawner::new(move |pm| {
            let builder = Assembler::new(filename);
            pm.spawn(builder.label(), builder, move |result| match result {
                Ok(bin) => on_complete(bin),
                Err(e) => Action::ShowError(e.to_string()),
            });
        })
        .into_action()
    }
}

impl TilePane for Editor {
    fn title(&self) -> egui::WidgetText {
        self.filename
            .clone()
            .map(|f| f.file_name().unwrap().to_str().unwrap().into())
            .unwrap_or("New File*".into())
    }

    fn ui(&mut self, ui: &mut Ui, tile_id: TileId) -> Option<Action> {
        let mut action = None;

        egui::Panel::top("panel").show(ui, |ui| {
            ui.horizontal(|ui| {
                if PaddedWidget::button("Build & Load").ui(ui).clicked() {
                    let Some(filename) = self.filename.clone() else {
                        action = Some(Action::ShowError("Error - no filename set".to_string()));
                        return;
                    };

                    action = Some(self.create_build_action(filename, |res| {
                        Action::LoadBinary(Data(res.to_memory_image()))
                    }));
                }

                if PaddedWidget::button("Build").ui(ui).clicked() {
                    let Some(filename) = self.filename.clone() else {
                        action = Some(Action::ShowError("Error - no filename set".to_string()));
                        return;
                    };

                    action = Some(self.create_build_action(filename.clone(), move |res| {
                        let filename = filename.with_extension("dsb");
                        let mut writer = File::create(&filename).unwrap();
                        res.write(&mut writer).unwrap();
                        Action::OpenFile(filename)
                    }));
                }

                PaddedWidget::label(
                    self.filename
                        .as_ref()
                        .map(|f| f.display().to_string())
                        .unwrap_or_else(|| String::from("New File")),
                )
                .color(Color32::DARK_GRAY)
                .ui(ui);
            });
        });

        self.editor
            .show_with_completer(ui, &mut self.buffer, &self.syntax, &mut self.completer);

        if ui.input(|i| i.key_pressed(Key::S) && i.modifiers.ctrl) {
            action = if let Some(filename) = self.filename.clone() {
                Some(Action::SaveFile(filename, tile_id))
            } else {
                Some(Action::RequestSaveAs(tile_id))
            }
        };

        action
    }

    fn as_any_mut(&mut self) -> &mut dyn Any {
        self
    }

    fn close_requires_confirmation(&mut self, _tile_id: TileId) -> bool {
        true
    }
}
