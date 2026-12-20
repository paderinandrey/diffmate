use super::checks::{Anchored, Notes, Unanchored};
use crate::error::Error;
use crate::gh::InlineComment;

pub(super) fn from_snapshot(
    snapshot: &str,
    publication_id: &str,
) -> Result<(String, Vec<InlineComment>), Error> {
    let review = compose(snapshot, Some(publication_id))?;
    Ok((review.body, review.comments))
}

pub(crate) struct Preview {
    pub body: String,
    pub comments: Vec<InlineComment>,
    pub general: usize,
}

pub(crate) fn preview(draft: &crate::store::status::DraftView) -> Result<Preview, Error> {
    let content = crate::store::publish::preview_content(draft);
    compose(&content, None)
}

fn compose(snapshot: &str, publication_id: Option<&str>) -> Result<Preview, Error> {
    let (loose, anchored, notes) = super::checks::payload(snapshot)?;
    let comments = anchored
        .into_iter()
        .map(|finding| comment(finding, publication_id.is_some()))
        .collect();
    Ok(Preview {
        body: text(&loose, &notes, publication_id),
        general: loose.len(),
        comments,
    })
}

fn comment(finding: Anchored, with_marker: bool) -> InlineComment {
    let mut body = format!("{}\n\n{}", finding.title, finding.body);
    if with_marker {
        body.push_str("\n\n<!-- diffmate:finding=");
        body.push_str(&finding.id);
        body.push_str(" -->");
    }
    InlineComment {
        path: finding.path,
        line: finding.line,
        side: finding.side,
        body,
    }
}

fn text(findings: &[Unanchored], notes: &Notes, publication_id: Option<&str>) -> String {
    let mut parts = Vec::new();
    for finding in findings {
        parts.push(section(finding));
    }
    if let Some(limitation) = &notes.limitation {
        parts.push(format!("Limitation: {limitation}"));
    }
    if !notes.future.is_empty() {
        let mut section = String::from("Future improvements");
        for item in &notes.future {
            section.push('\n');
            section.push_str("- ");
            section.push_str(item);
        }
        parts.push(section);
    }
    if let Some(id) = publication_id {
        parts.push(format!("<!-- diffmate:publication={id} -->"));
    }
    parts.join("\n\n")
}

fn section(finding: &Unanchored) -> String {
    match &finding.path {
        Some(path) => format!("{path}\n\n{}\n\n{}", finding.title, finding.body),
        None => format!("{}\n\n{}", finding.title, finding.body),
    }
}
