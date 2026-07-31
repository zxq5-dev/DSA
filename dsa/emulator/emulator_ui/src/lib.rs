use crate::ui::DamnSimpleUI;
use eframe::NativeOptions;
use emulator_core::EmulatorController;

pub mod ui;
pub mod args;
pub mod state;

pub fn run_app(mut controller: EmulatorController) -> eframe::Result<()> {
    // initialise emulator
    controller.run().unwrap();

    eframe::run_native(
        "Damn Simple Architecture",
        NativeOptions::default(),
        Box::new(|cc| Ok(Box::new(DamnSimpleUI::new(cc, controller)))),
    )
}