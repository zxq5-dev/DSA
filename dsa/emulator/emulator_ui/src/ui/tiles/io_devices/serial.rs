use crate::state::Action;
use crate::ui::tiles::TilePane;
use egui::{Ui, WidgetText};
use egui_tiles::TileId;
use emulator_core::devices::serial::Serial;
use std::any::Any;

impl TilePane for Serial {
    fn title(&self) -> WidgetText {
        "Serial".into()
    }
    fn ui(&mut self, ui: &mut Ui, _tile_id: TileId) -> Option<Action> {
        self.update();

        // Text field for input and a send button
        ui.text_edit_multiline(&mut self.write_buff);
        if ui.button("Send").clicked() {
            self.write_buff.push(0 as char);
            for byte in self.write_buff.bytes() {
                let _ = self.write_tx.send(byte);
            }
            self.write_buff.clear();
        }

        // Display received data
        ui.label(String::from_utf8(self.read_buff.clone()).unwrap());
        if ui.button("Clear").clicked() {
            self.read_buff.clear();
        }
        
        None
    }

    fn as_any_mut(&mut self) -> &mut dyn Any {
        self
    }
}
