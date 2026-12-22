mod transport;
use crate::error::Error;
use transport::classify_detail;

#[cfg(test)]
mod tests;

pub(crate) fn status_token(detail: &str) -> Option<u16> {
    let mut rest = detail;
    while let Some(at) = rest.find("HTTP ") {
        rest = &rest[at + "HTTP ".len()..];
        let digits = rest.bytes().take_while(u8::is_ascii_digit).count();
        if digits == 3
            && let Some(token) = rest.get(..digits)
            && let Ok(code) = token.parse::<u16>()
            && (100..600).contains(&code)
        {
            return Some(code);
        }
    }
    None
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) struct ReadFailure {
    pub code: &'static str,
    pub message: &'static str,
}

const TIMEOUT: [ReadFailure; 2] = [
    ReadFailure {
        code: "pr_timeout",
        message: "gh pr view: timed out",
    },
    ReadFailure {
        code: "login_timeout",
        message: "gh api user: timed out",
    },
];
const NETWORK: [ReadFailure; 2] = [
    ReadFailure {
        code: "pr_network",
        message: "gh pr view: temporary network or server error",
    },
    ReadFailure {
        code: "login_network",
        message: "gh api user: temporary network or server error",
    },
];
const RATE_LIMIT: [ReadFailure; 2] = [
    ReadFailure {
        code: "pr_rate_limit",
        message: "gh pr view: rate limited",
    },
    ReadFailure {
        code: "login_rate_limit",
        message: "gh api user: rate limited",
    },
];

impl ReadFailure {
    fn all() -> impl Iterator<Item = Self> {
        TIMEOUT.into_iter().chain(NETWORK).chain(RATE_LIMIT)
    }

    pub fn from_code(code: &str) -> Option<Self> {
        Self::all().find(|f| f.code == code)
    }

    pub fn classify(error: &Error) -> Option<Self> {
        let Error::Command {
            program: "gh",
            args,
            detail,
        } = error
        else {
            return None;
        };
        let [view, login] = classify_detail(detail)?;
        match args.as_str() {
            "api user" => Some(login),
            arg if arg == "pr view" || arg.starts_with("pr view ") => Some(view),
            _ => None,
        }
    }
}
