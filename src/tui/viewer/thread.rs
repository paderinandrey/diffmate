use super::{Note, Viewer};
impl Viewer {
    pub fn thread_state(&self) -> Option<bool> {
        let Note::Thread(n) = self.note()? else {
            return None;
        };
        Some(self.threads.as_ref()?.items[n].resolved)
    }

    pub fn selected_thread(&self) -> Result<crate::gh::Thread, &'static str> {
        let Some(Note::Thread(n)) = self.note() else {
            return Err("Select a GitHub thread first.");
        };
        let snapshot = self.threads.as_ref().ok_or("GitHub threads unavailable.")?;
        let t = &snapshot.items[n];
        if !snapshot.matched {
            return Err("Thread belongs to a different or unknown head. Refresh or review again.");
        }
        if t.id.as_deref().is_none_or(str::is_empty) {
            return Err("Missing GitHub thread ID. Press G to refresh.");
        }
        if t.incomplete || t.comments.is_empty() {
            return Err("Incomplete thread. Check it on GitHub.");
        }
        Ok(t.clone())
    }
}
