#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Author {
    Claude,
    Codex,
}

fn signature(line: &str) -> Option<Author> {
    let (name, email) = line.trim().strip_suffix('>')?.split_once('<')?;
    let name = name.trim().to_ascii_lowercase();
    let email = email.to_ascii_lowercase();
    if !email.contains('@') || email.contains([' ', '<', '>']) {
        return None;
    }
    match name.as_str() {
        "claude" | "claude code" if !email.ends_with("@openai.com") => Some(Author::Claude),
        "codex" | "openai codex" if !email.ends_with("@anthropic.com") => Some(Author::Codex),
        _ if name.starts_with("claude ") && email == "noreply@anthropic.com" => {
            Some(Author::Claude)
        }
        _ => None,
    }
}

pub(super) fn author(output: &[u8]) -> Option<Author> {
    let text = std::str::from_utf8(output).ok()?.strip_suffix('\0')?;
    let mut found = None;
    for (index, commit) in text.split('\0').enumerate() {
        if index >= 1000 || commit.trim().is_empty() {
            return None;
        }
        for line in commit.trim().lines() {
            let current = signature(line)?;
            if found.is_some_and(|first| first != current) {
                return None;
            }
            found = Some(current);
        }
    }
    found
}

#[cfg(test)]
mod tests {
    use super::{Author, author};
    const CLAUDE: &str = "Claude Opus 4.5 <noreply@anthropic.com>\n\0";
    const CODEX: &str = "Codex <codex@openai.com>\n\0";

    #[test]
    fn only_consistent_explicit_attribution_counts() {
        assert_eq!(author(CLAUDE.repeat(2).as_bytes()), Some(Author::Claude));
        assert_eq!(author(CODEX.as_bytes()), Some(Author::Codex));
        for text in [
            format!("{CLAUDE}{CODEX}"),
            format!("\0{CODEX}"),
            format!("{CLAUDE}\0"),
            "Claude <codex@openai.com>\0".into(),
            "Claude-like <person@example.org>\0".into(),
            CLAUDE.repeat(1001),
        ] {
            assert_eq!(author(text.as_bytes()), None);
        }
    }

    proptest::proptest! {
        #[test]
        fn unknown_commit_blocks_routing(bytes: Vec<u8>) {
            let mut input = vec![0];
            input.extend(bytes);
            proptest::prop_assert_eq!(author(&input), None);
        }
    }
}
