use crate::state::Action;
use crate::ui::tiles::TilePane;
use eframe::epaint::Direction;
use egui::{Ui, WidgetText};
use egui_tiles::TileId;
use emulator_core::config::VERSION;
use std::any::Any;

pub struct AboutScreen;

impl TilePane for AboutScreen {
    fn title(&self) -> WidgetText {
        "About DSA".into()
    }

    fn ui(&mut self, ui: &mut Ui, _tile_id: TileId) -> Option<Action> {

        ui.with_layout(
            egui::Layout::centered_and_justified(Direction::TopDown)
                .with_main_align(egui::Align::Center),
            |ui| {

                // title
                ui.heading(format!("Damn Simple Architecture v{} 🚀", VERSION));
            },
        );

        None
    }

    fn as_any_mut(&mut self) -> &mut dyn Any {
        self
    }
}