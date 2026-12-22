use super::{NETWORK, RATE_LIMIT, ReadFailure, TIMEOUT, status_token};

pub(super) fn classify_detail(detail: &str) -> Option<[ReadFailure; 2]> {
    if let Some(code) = status_token(&detail.to_ascii_uppercase()) {
        return match code {
            408 => Some(TIMEOUT),
            429 => Some(RATE_LIMIT),
            500..=599 => Some(NETWORK),
            _ => None,
        };
    }
    let text = detail.to_ascii_lowercase();
    let mentions = |patterns: &[&str]| patterns.iter().any(|s| text.contains(s));
    if mentions(&[
        "not logged",
        "authentication required",
        "requires authentication",
        "authentication failed",
        "permission denied",
        "bad credentials",
        "invalid token",
    ]) {
        return None;
    }
    if mentions(&[
        "timed out",
        "i/o timeout",
        "handshake timeout",
        "deadline exceeded",
        "request timeout",
    ]) {
        return Some(TIMEOUT);
    }
    if mentions(&[
        "connection reset",
        "connection refused",
        "network is unreachable",
        "no such host",
        "temporary failure in name resolution",
        "could not resolve host",
        "unexpected eof",
        "connection aborted",
        "error connecting to api.github.com",
        "connection lost",
        "broken pipe",
    ]) {
        return Some(NETWORK);
    }
    None
}
