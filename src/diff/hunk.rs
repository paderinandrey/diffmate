use std::iter::Peekable;

pub(crate) struct Code<'a> {
    pub old: Option<u32>,
    pub new: Option<u32>,
    pub text: &'a str,
    pub no_newline: bool,
}

pub(super) struct Header {
    old: (u32, u32),
    new: (u32, u32),
}

fn range(text: &str) -> Option<(u32, u32)> {
    match text.split_once(',') {
        Some((start, count)) => Some((start.parse().ok()?, count.parse().ok()?)),
        None => Some((text.parse().ok()?, 1)),
    }
}

pub(super) fn header(line: &str) -> Option<Header> {
    let rest = line.strip_prefix("@@ -")?;
    let (old, rest) = rest.split_once(" +")?;
    let (new, _) = rest.split_once(" @@")?;
    Some(Header {
        old: range(old)?,
        new: range(new)?,
    })
}

pub(super) fn consume<'a, I: Iterator<Item = &'a str>>(
    header: &Header,
    lines: &mut Peekable<I>,
    mut emit: impl FnMut(Code<'a>),
) {
    let ((mut old, mut old_left), (mut new, mut new_left)) = (header.old, header.new);
    while old_left > 0 || new_left > 0 {
        let Some(&line) = lines.peek() else { return };
        let (left, right) = match line.as_bytes().first() {
            Some(b'\\') => {
                lines.next();
                continue;
            }
            Some(b'-') => (true, false),
            Some(b'+') => (false, true),
            Some(b' ') | None => (true, true),
            Some(_) => return,
        };
        lines.next();
        emit(Code {
            old: left.then_some(old),
            new: right.then_some(new),
            text: line.get(1..).unwrap_or_default(),
            no_newline: lines.next_if_eq(&"\\ No newline at end of file").is_some(),
        });
        if left {
            old = old.saturating_add(1);
            old_left = old_left.saturating_sub(1);
        }
        if right {
            new = new.saturating_add(1);
            new_left = new_left.saturating_sub(1);
        }
    }
}
