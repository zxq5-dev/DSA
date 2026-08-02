pub mod text;

use dsa_emulator::processor::RunningState;
use zxq5_egui::buttons::StatusIndicator;

pub struct StateWrapper(pub RunningState);

impl StatusIndicator for StateWrapper {
    fn color(&self) -> egui::Color32 {
        match self.0 {
            RunningState::Running => egui::Color32::GREEN,
            RunningState::Paused => egui::Color32::YELLOW,
            RunningState::Halted => egui::Color32::ORANGE,
            RunningState::Breakpoint(_) => egui::Color32::RED,
            RunningState::Shutdown => egui::Color32::BLUE,
        }
    }

    fn label(&self) -> String {
        match self.0 {
            RunningState::Running => "Running".into(),
            RunningState::Paused => "Paused".into(),
            RunningState::Halted => "Halted".into(),
            RunningState::Breakpoint(addr) => format!("Breakpoint @ {addr:#06x}"),
            RunningState::Shutdown => "Shutdown".into(),
        }
    }
}

