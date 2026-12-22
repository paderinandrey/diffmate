use super::ReadFailure;
use crate::error::Error;

fn lookup(program: &'static str, args: &str, detail: &str) -> Option<ReadFailure> {
    ReadFailure::classify(&Error::Command {
        program,
        args: args.into(),
        detail: detail.into(),
    })
}

#[test]
fn retry_only_recognized_transient_lookup_failures() {
    for detail in [
        "timed out after 5s",
        "exit status 1: HTTP 408",
        "HTTP 429",
        "HTTP 502",
        "dial tcp: lookup api.github.com: no such host",
        "TLS handshake timeout",
        "connection reset by peer",
        "network is unreachable",
        "unexpected EOF",
    ] {
        for args in ["pr view", "api user"] {
            let issue = lookup("gh", args, detail).unwrap();
            assert!(issue.message.contains(args));
            assert_eq!(ReadFailure::from_code(issue.code), Some(issue));
        }
    }
    assert!(
        lookup(
            "gh",
            "pr view https://github.com/o/r/pull/42 --json number",
            "HTTP 503"
        )
        .is_some()
    );
}

#[test]
fn reject_auth_errors_other_commands_and_ambiguous_messages() {
    for detail in [
        "HTTP 401",
        "HTTP 403: rate limit",
        "HTTP 404: timeout",
        "HTTP 422: connection reset",
        "not logged in",
        "authentication required",
        "permission denied: timed out",
        "exit status 1: unknown flag",
        "unknown",
        "output exceeds the size limit",
        "Could not resolve to a Repository with the name 'o/timeout'",
    ] {
        assert!(lookup("gh", "pr view", detail).is_none(), "{detail}");
    }
    for args in [
        "pr review",
        "api --method POST",
        "api user/repos",
        "search prs",
        "auth status",
    ] {
        assert!(lookup("gh", args, "HTTP 500").is_none());
    }
    assert!(lookup("git", "pr view", "HTTP 500").is_none());
    assert!(ReadFailure::classify(&Error::NoHome).is_none());
}
