use super::diff_search::DiffQuery;
use super::model::Session;

impl Session {
    pub(super) fn jump_diff_query(&mut self, reverse: bool) {
        let Some(draft) = self.displayed_draft().cloned() else {
            return;
        };
        let (Some(view), Some(query)) = (&mut self.viewer, &mut self.diff_query) else {
            return;
        };
        match query {
            DiffQuery::Prompt { text, anchor } => {
                if text.is_empty() {
                    self.set_notice("/".into());
                    return;
                }
                let Some(hits) = view.query_hits(text, *anchor) else {
                    self.set_notice("No matches".into());
                    return;
                };
                *query = DiffQuery::Matches(hits);
            }
            DiffQuery::Matches(hits) => hits.advance(view, reverse),
        }
        if let DiffQuery::Matches(hits) = query {
            view.reveal_hit(&draft, hits);
            let notice = hits.counter();
            self.set_notice(notice);
        }
    }
}
