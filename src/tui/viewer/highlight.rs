use crate::render::sanitize;
use ratatui::{
    style::{Color, Style},
    text::{Line, Span},
};
use syntect::{
    easy::HighlightLines,
    highlighting::{Theme, ThemeSet},
    parsing::SyntaxSet,
};

pub(super) struct Syntax {
    set: SyntaxSet,
    theme: Option<Theme>,
}

impl Syntax {
    pub fn load() -> Self {
        Self {
            set: SyntaxSet::load_defaults_newlines(),
            theme: ThemeSet::load_defaults().themes.remove("base16-ocean.dark"),
        }
    }

    pub fn painter(&self, path: &str) -> Option<Painter<'_>> {
        let name = path.rsplit('/').next()?;
        let syntax = self
            .set
            .find_syntax_by_extension(name)
            .or_else(|| self.set.find_syntax_by_extension(name.rsplit('.').next()?))?;
        Some(Painter {
            set: &self.set,
            lines: HighlightLines::new(syntax, self.theme.as_ref()?),
        })
    }
}

pub(super) struct Painter<'a> {
    set: &'a SyntaxSet,
    lines: HighlightLines<'a>,
}

pub(super) fn line(
    raw: &str,
    painter: &mut Option<Painter<'_>>,
    budget: &mut usize,
) -> Line<'static> {
    let mut clean = sanitize(raw).replace('\t', "    ");
    if clean.len() > 1500 || *budget < clean.len() + 1 {
        *painter = None;
        return Line::raw(clean);
    }
    let Some(active) = painter else {
        return Line::raw(clean);
    };
    *budget -= clean.len() + 1;
    clean.push('\n');
    if let Ok(parts) = active.lines.highlight_line(&clean, active.set) {
        let spans = parts
            .into_iter()
            .filter_map(|(style, text)| {
                let value = text.trim_end_matches('\n');
                let c = style.foreground;
                (!value.is_empty()).then(|| {
                    Span::styled(value.to_owned(), Style::new().fg(Color::Rgb(c.r, c.g, c.b)))
                })
            })
            .collect::<Vec<_>>();
        return Line::from(spans);
    }
    *painter = None;
    clean.pop();
    Line::raw(clean)
}
