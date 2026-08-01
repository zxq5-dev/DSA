use std::fmt::Debug;
use std::sync::{mpsc, Arc};
use crate::process::AgentSink::{Callback, Channel};


pub struct ProcessAgent {
    sink: Arc<AgentSink>,
}

impl ProcessAgent {
    pub fn new(tx: mpsc::Sender<String>) -> Self {
        Self { sink: Arc::new(Channel(tx)) }
    }

    fn new_sync(f: impl Fn(&str) + Send + Sync + 'static) -> Self {
        Self { sink: Arc::new(Callback(Box::new(f))) }
    }

    pub fn log(&self, msg: impl Into<String>) {
        let msg = msg.into();
        match &*self.sink {
            Channel(tx) => { let _ = tx.send(msg); }
            Callback(f) => f(&msg),
        }
    }
}

enum AgentSink {
    Channel(mpsc::Sender<String>),
    Callback(Box<dyn Fn(&str) + Send + Sync>)
}

pub trait TraceableProcess: Debug + Send + 'static {
    type Output: Send + 'static;
    type Error: std::error::Error + Send + 'static;

    fn label(&self) -> String {
        format!("{self:?}")
    }

    fn run(self: Box<Self>, ctx: ProcessAgent) -> Result<Self::Output, Self::Error>;

    ///
    fn run_sync(self) -> Result<Self::Output, Self::Error>
    where
        Self: Sized
    {
        Self::run(
            Box::new(self),
            ProcessAgent::new_sync(|line| println!("{line}") )
        )
    }
}