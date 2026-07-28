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

    pub fn ui(&mut self, ui: &mut Ui) {
        for handle in &mut self.handles {
            let is_finished = handle.join_handle
                .as_ref()
                .is_some_and(|jh| jh.is_finished());

            if is_finished {
                if let Some(jh) = handle.join_handle.take() {
                    println!("finished! {}", handle.name);
                    if let Ok(action) = jh.join() {
                        self.terminated_actions.push_back(action);
                    }
                }
            }
        }

        ui.horizontal(|ui| {
            for h in &self.handles {
                ui.label(&h.name);
            };
        });
    }
}