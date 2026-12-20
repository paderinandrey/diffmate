use std::path::{Path, PathBuf};
pub(super) fn args(editor: &str, path: &Path, line: u32) -> (Vec<String>, PathBuf) {
    let mut argv: Vec<_> = editor.split_ascii_whitespace().map(str::to_owned).collect();
    let command = argv
        .first()
        .and_then(|s| Path::new(s).file_name())
        .and_then(|s| s.to_str());
    let mut target = path.to_owned();
    match command {
        Some("code" | "code-insiders" | "cursor" | "codium") => {
            argv.extend(["--wait".into(), "--goto".into()]);
            target = PathBuf::from(format!("{}:{line}", path.display()));
        }
        Some("idea" | "rustrover" | "goland" | "pycharm") => {
            argv.extend(["--wait".into(), "--line".into(), line.to_string()]);
        }
        Some("vim" | "vi" | "nvim") => argv.extend([
            "-R".into(),
            "-n".into(),
            "--cmd".into(),
            "set nomodeline".into(),
            format!("+{line}"),
        ]),
        Some("nano" | "emacs" | "emacsclient") => argv.push(format!("+{line}")),
        _ => {}
    }
    (argv, target)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn supported_editors_get_a_line_and_a_single_absolute_path() {
        let path = Path::new("/private/tmp/with spaces/f.rs");
        let (argv, location) = args("code --reuse-window", path, 21);
        assert_eq!(argv, ["code", "--reuse-window", "--wait", "--goto"]);
        assert_eq!(location, Path::new("/private/tmp/with spaces/f.rs:21"));
        let (argv, location) = args("idea", path, 6);
        assert_eq!(argv, ["idea", "--wait", "--line", "6"]);
        assert_eq!(location, path);
        assert_eq!(args("nano", path, 9).0, ["nano", "+9"]);
    }
}
