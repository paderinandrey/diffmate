use crate::cancel::CancelRx;
use std::path::PathBuf;
use tokio::sync::mpsc::UnboundedSender;

pub(crate) struct AgentRequest {
    pub worktree: PathBuf,
    pub(crate) codex_model: Option<String>,
    pub context_dir: PathBuf,
    pub prompt_file: PathBuf,
    pub(super) cancel: Option<CancelRx>,
    pub(super) guard_dir: Option<PathBuf>,
    pub(super) spawn_hook: Option<UnboundedSender<u32>>,
}

impl AgentRequest {
    #[cfg(test)]
    pub fn cancel_receiver(&self) -> Option<CancelRx> {
        self.cancel.clone()
    }

    pub fn new(worktree: PathBuf, context_dir: PathBuf, prompt_file: PathBuf) -> AgentRequest {
        AgentRequest {
            worktree,
            codex_model: None,
            context_dir,
            prompt_file,
            cancel: None,
            guard_dir: None,
            spawn_hook: None,
        }
    }

    pub fn with_cancel(mut self, cancel: CancelRx) -> AgentRequest {
        self.cancel = Some(cancel);
        self
    }

    pub fn with_guard(mut self, dir: PathBuf) -> AgentRequest {
        self.guard_dir = Some(dir);
        self
    }

    pub fn with_spawn_hook(mut self, hook: UnboundedSender<u32>) -> AgentRequest {
        self.spawn_hook = Some(hook);
        self
    }
}
