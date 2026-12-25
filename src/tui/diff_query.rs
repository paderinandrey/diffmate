use super::diff_search::Landed;
use super::model::Session;
use super::viewer::QueryPlace;

impl Session {
    pub(super) fn commit_diff_query(&mut self) {
        let Some(query) = self.diff_query.as_ref() else {
            return;
        };
        if query.text.is_empty() {
            self.set_notice("/".into());
            return;
        }
        self.jump_diff_query(query.anchor, false, true);
    }

    pub(super) fn step_diff_query(&mut self, reverse: bool) {
        let place = self.diff_step_place();
        self.jump_diff_query(place, reverse, false);
    }

    fn diff_step_place(&self) -> QueryPlace {
        let Some(query) = self.diff_query.as_ref() else {
            return QueryPlace::BeforeFile { file: 0 };
        };
        if let Some(landed) = &query.landed
            && self
                .viewer
                .as_ref()
                .is_some_and(|view| view.at_cursor(landed.file, landed.cursor, landed.horizontal))
        {
            return landed.place;
        }
        self.viewer
            .as_deref()
            .map_or(query.anchor, super::viewer::Viewer::query_place)
    }

    fn jump_diff_query(&mut self, place: QueryPlace, reverse: bool, from_prompt: bool) {
        let Some(text) = self.diff_query.as_ref().map(|query| query.text.clone()) else {
            return;
        };
        let Some(draft) = self.displayed_draft().cloned() else {
            return;
        };
        let landed = self.land_diff_hit(&draft, &text, place, reverse);
        let Some((index, total, landed)) = landed else {
            self.set_notice("No matches".into());
            return;
        };
        if let Some(query) = self.diff_query.as_mut() {
            query.open = false;
            query.remembered = true;
            if from_prompt {
                query.anchor = place;
            }
            query.landed = Some(landed);
        }
        self.set_notice(format!("{} of {}", index + 1, total));
    }

    fn land_diff_hit(
        &mut self,
        draft: &crate::store::status::DraftView,
        text: &str,
        place: QueryPlace,
        reverse: bool,
    ) -> Option<(usize, usize, Landed)> {
        let view = self.viewer.as_mut()?;
        let hits = view.query_hits(text);
        let index = view.next_query_hit(&hits, place, reverse)?;
        let hit = &hits[index];
        let at = super::viewer::hits::place_of(hit);
        view.reveal_hit(draft, hit);
        Some((
            index,
            hits.len(),
            Landed {
                file: view.file_index(),
                cursor: view.cursor_index(),
                horizontal: view.horizontal_offset(),
                place: at,
            },
        ))
    }
}
