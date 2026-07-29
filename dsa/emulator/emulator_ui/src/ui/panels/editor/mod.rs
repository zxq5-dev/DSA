use crate::ui::Action;
use crate::ui::panels::TilePane;
use common::process::{ProcessAgent, TraceableProcess};
use egui::{Key, Ui};
use egui_code_editor::CodeEditor;
use egui_tiles::TileId;
use std::any::Any;
use std::io::Error;
use std::path::{Path, PathBuf};
use std::thread;
use std::time::Duration;
use assembler::prelude::Assembler;
use theme::THEME;
use crate::ui::DataSource::Data;

mod syntax;
mod theme;

pub struct Editor {
    buffer: String,
    filename: Option<PathBuf>,
    editor: CodeEditor,
}

impl Default for Editor {
    fn default() -> Self {
        Self {
            buffer: String::new(),
            filename: None,
            editor: CodeEditor::default().with_fontsize(12.0).with_theme(THEME).with_numlines(true),
        }
    }
}

impl Editor {
    pub fn new_open(path: &Path) -> Self {
        Self {
            buffer: std::fs::read_to_string(path).unwrap(),
            filename: Some(path.to_path_buf()),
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
}

impl TilePane for Editor {
    fn title(&self) -> egui::WidgetText {
        self.filename.clone()
            .map(|f| f.file_name().unwrap().to_str().unwrap().into())
            .unwrap_or("New File*".into())
    }

    fn ui(&mut self, ui: &mut Ui, tile_id: TileId) -> Option<Action> {

        let response = egui::Panel::top("panel").show(ui, |ui| {
            let mut action = None;

            if let Some(filename) = self.filename.as_ref() {
                ui.label(filename.display().to_string());
            } else {
                ui.label("New File*");
            }

            if ui.button("Build").clicked() {

                let Some(filename) = self.filename.clone() else {
                    println!("error!");
                    return None;
                };

                action = Some(Action::SpawnProcess(Box::new(move |pm| {
                    pm.spawn(
                        "Assembler",
                        Assembler::new(filename),
                        move |result| {
                            return if let Ok(bin) = result {
                                Action::LoadBinary(Data(bin.to_memory_image()))
                            } else {
                                Action::None
                            }
                        }
                    );
                })));
            };

            action
        });

        if let Some(action) = response.inner {
            return Some(action);
        }

        self.editor.show(ui, &mut self.buffer, &syntax::dsa());

        if ui.input(|i| i.key_pressed(Key::S) && i.modifiers.ctrl) {
            return if let Some(filename) = self.filename.clone() {
                Some(Action::SaveFile(filename, tile_id))
            } else {
                Some(Action::RequestSaveAs(tile_id))
            }
        };

        None
    }

    fn as_any_mut(&mut self) -> &mut dyn Any { self }

    fn close_requires_confirmation(&mut self, _tile_id: TileId) -> bool {
        true
    }
}


















