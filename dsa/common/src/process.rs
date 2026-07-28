use std::fmt::Debug;
use std::sync::mpsc;

#[derive(Debug, Clone)]
pub struct ProcessAgent {
    tx: mpsc::Sender<String>,
}

impl ProcessAgent {
    pub fn new(tx: mpsc::Sender<String>) -> Self {
        Self { tx }
    }

    pub fn log(&self, msg: impl Into<String>) {
        let _ = self.tx.send(msg.into());
    }
}

pub trait TraceableProcess: Debug + Send + 'static {
    type Output: Send + 'static;
    type Error: std::error::Error + Send + 'static;
    fn run(self: Box<Self>, ctx: ProcessAgent) -> Result<Self::Output, Self::Error>;
}