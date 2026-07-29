use crate::ui::Action;
use common::process::{ProcessAgent, TraceableProcess};
use egui::Ui;
use std::collections::VecDeque;
use std::sync::mpsc;
use std::thread::JoinHandle;

pub type ProcessSpawner = Box<dyn FnOnce(&mut ProcessManager) + Send>;

pub struct ProcessHandle {
    id: usize,
    name: String,
    rx: mpsc::Receiver<String>,
    join_handle: Option<JoinHandle<Action>>,

    // current process state
    logs: Vec<String>,
}

impl ProcessHandle {
    pub fn spawn<P: TraceableProcess>(
        id: usize,
        name: impl Into<String>,
        process: P,
        on_complete: impl FnOnce(Result<P::Output, P::Error>) -> Action + Send + 'static
    ) -> Self {
        let (tx, rx) = mpsc::channel::<String>();
        let agent = ProcessAgent::new( tx );

        let join_handle = std::thread::spawn(move || {
            let result = TraceableProcess::run(Box::new(process), agent);
            on_complete(result)
        });

        Self {
            rx, id, name: name.into(), join_handle: Some(join_handle), logs: Vec::new()
        }
    }
}

#[derive(Default)]
pub struct ProcessManager {
    _id_counter: usize,

    handles: Vec<ProcessHandle>,
    terminated_actions: VecDeque<Action>,
    active_tab: Option<usize>,
}

impl ProcessManager {
    pub fn new() -> Self {
        Default::default()
    }

    fn new_id(&mut self) -> usize {
        let id = self._id_counter;
        self._id_counter += 1;
        id
    }

    pub fn get_action(&mut self) -> Option<Action> {
        self.terminated_actions.pop_front()
    }

    pub fn spawn<P: TraceableProcess>(&mut self, process: P, on_complete: impl FnOnce(Result<P::Output, P::Error>) -> Action + Send + 'static) {
        let handle = ProcessHandle::spawn(self.new_id(), "process", process, on_complete);
        self.handles.push(handle);
    }

    fn drain_logs(&mut self) {
        for handle in &mut self.handles {
            while let Ok(line) = handle.rx.try_recv() {
                handle.logs.push(line);
            }
        }
    }

    /// Checks for finished processes and queues their resulting Actions.
    fn poll_finished(&mut self) {
        for handle in &mut self.handles {
            let is_finished = handle.join_handle.as_ref().is_some_and(|jh| jh.is_finished());
            if is_finished {
                if let Some(jh) = handle.join_handle.take() {
                    if let Ok(action) = jh.join() {
                        self.terminated_actions.push_back(action);
                    }
                }
            }
        }
    }

    pub fn ui(&mut self, ui: &mut egui::Ui) {
        self.drain_logs();
        self.poll_finished();

        if self.handles.is_empty() {
            ui.centered_and_justified(|ui| {
                ui.weak("No processes running.");
            });
            return;
        }

        // keep active_tab pointing at something valid
        if !self.active_tab.map_or(false, |id| self.handles.iter().any(|h| h.id == id)) {
            self.active_tab = self.handles.first().map(|h| h.id);
        }

        // --- tab bar ---
        ui.horizontal(|ui| {
            for handle in &self.handles {
                let selected = self.active_tab == Some(handle.id);
                let running = handle.join_handle.is_some();

                let label = if running {
                    format!("● {}", handle.name)
                } else {
                    format!("○ {}", handle.name)
                };

                if ui.selectable_label(selected, label).clicked() {
                    self.active_tab = Some(handle.id);
                }
            }
        });

        ui.separator();

        // --- close button for the active tab ---
        if let Some(active_id) = self.active_tab {
            ui.horizontal(|ui| {
                if let Some(handle) = self.handles.iter().find(|h| h.id == active_id) {
                    ui.label(egui::RichText::new(&handle.name).strong());
                }

                if ui.small_button("✕ Close").clicked() {
                    self.handles.retain(|h| h.id != active_id);
                    self.active_tab = self.handles.first().map(|h| h.id);
                }
            });

            ui.separator();

            // --- log view for the active tab ---
            if let Some(handle) = self.handles.iter().find(|h| h.id == active_id) {
                egui::ScrollArea::vertical()
                    .id_salt(("process_log", active_id))
                    .stick_to_bottom(true)
                    .auto_shrink([false, false])
                    .show(ui, |ui| {
                        for line in &handle.logs {
                            ui.monospace(line);
                        }
                    });
            }
        }
    }
}