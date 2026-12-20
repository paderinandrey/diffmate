use super::{Entry, File, Syntax, Viewer, valid};
use crate::{git::Git, paths::Paths, store::status::DraftView};
impl Viewer {
    pub async fn context(
        &mut self,
        git: &impl Git,
        paths: &Paths,
        draft: &DraftView,
        colors: bool,
    ) -> Result<(), String> {
        let note = self.entries[self.cursor];
        let place = self.location(draft, paths);
        if self.expanded.is_none() {
            if !valid(&self.base) || !valid(&self.head) {
                return Err("Missing pinned revisions".into());
            }
            let repo = paths.repo_dir(&self.pr.owner, &self.pr.repo);
            let file = self.current();
            let mut names: Vec<_> = file
                .old
                .iter()
                .chain(&file.new)
                .map(String::as_str)
                .collect();
            names.dedup();
            if names.is_empty() {
                return Err("No text changes to expand".into());
            }
            let bytes = git
                .context_diff(&repo, &self.base, &self.head, &names)
                .await
                .map_err(|e| format!("Context unavailable: {e}"))?;
            if bytes.len() > 2 * 1024 * 1024 {
                return Err("Expanded patch exceeds 2 MiB".into());
            }
            let name = self.current().name.clone();
            let file = tokio::task::spawn_blocking(move || {
                let text = String::from_utf8_lossy(&bytes);
                let file = crate::diff::files(&text)
                    .into_iter()
                    .find(|f| f.path() == Some(&name))?;
                let syntax = colors.then(Syntax::load);
                let mut budget = 128 * 1024;
                Some(File::parse(file, syntax.as_ref(), &mut budget))
            })
            .await
            .map_err(|e| e.to_string())?
            .ok_or("No extra context for this file")?;
            self.expanded = Some(file);
        } else {
            self.expanded = None;
        }
        self.rebuild(draft);
        self.cursor = 0;
        self.scroll = 0;
        if !matches!(note, Entry::Code(_))
            && let Some(index) = self.entries.iter().position(|item| *item == note)
        {
            self.cursor = index;
        } else if let Some(place) = place {
            let left = place.sha == self.base;
            self.cursor = self
                .entries
                .iter()
                .position(|entry| {
                    let Entry::Code(pair) = entry else {
                        return false;
                    };
                    let rows = &self.current().rows;
                    if left {
                        pair.left.and_then(|i| rows[i].left) == Some(place.line)
                    } else {
                        pair.right.and_then(|i| rows[i].right) == Some(place.line)
                    }
                })
                .unwrap_or(0);
        }
        Ok(())
    }
}
