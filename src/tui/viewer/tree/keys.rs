use super::{KeyCode, Tree};

impl Tree {
    fn fold(&mut self, index: usize) {
        self.rows[index].folded = !self.rows[index].folded;
        self.visible.clear();
        let mut skip = usize::MAX;
        for (i, row) in self.rows.iter().enumerate() {
            if row.depth > skip {
                continue;
            }
            self.visible.push(i);
            skip = if row.folded { row.depth } else { usize::MAX };
        }
    }

    pub(super) fn navigate(&mut self, key: KeyCode) -> Option<usize> {
        use KeyCode::{Down, End, Enter, Home, Left, PageDown, PageUp, Right, Up};
        let last = self.visible.len() - 1;
        let index = self.visible[self.cursor];
        let row = &self.rows[index];
        let folder = row.file.is_none();
        match key {
            Down => self.cursor = (self.cursor + 1).min(last),
            Up => self.cursor = self.cursor.saturating_sub(1),
            PageDown => self.cursor = (self.cursor + self.height).min(last),
            PageUp => self.cursor = self.cursor.saturating_sub(self.height),
            Home => self.cursor = 0,
            End => self.cursor = last,
            Left if folder && !row.folded => self.fold(index),
            Left => {
                if let Some(parent) = row.parent
                    && let Ok(pos) = self.visible.binary_search(&parent)
                {
                    self.cursor = pos;
                }
            }
            Right if row.folded => self.fold(index),
            Right if folder => self.cursor = (self.cursor + 1).min(last),
            Enter if folder => self.fold(index),
            Enter => return row.file,
            _ => {}
        }
        None
    }
}
