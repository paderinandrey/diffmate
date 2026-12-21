use super::contract;
use crate::agent::{AgentRequest, supervisor};
use crate::error::Error;
use crate::proc::Limits;
use crate::procenv::Pairs;
use std::ffi::OsStr;
pub(crate) async fn probe(env: &Pairs, request: Option<&AgentRequest>) -> Result<bool, Error> {
    for args in [
        vec!["--version".into()],
        vec!["exec".into(), "--help".into()],
    ] {
        let limits = Limits {
            stdout: 128 << 10,
            stderr: 64 << 10,
        };
        let run = supervisor::capture(OsStr::new("codex"), &args, env, request, false, limits);
        let Some(done) = Box::pin(run).await.map_err(Error::io("probe codex"))? else {
            return Ok(false);
        };
        let text = String::from_utf8_lossy(&done.stdout);
        let supported = if args.len() == 1 {
            crate::agent::probe::parse_version(&text).is_some_and(|version| version >= (0, 179, 0))
        } else {
            contract::FLAGS
                .iter()
                .chain(&[
                    "--output-schema",
                    "--sandbox",
                    "--model",
                    "--enable",
                    "--disable",
                ])
                .all(|flag| text.contains(flag))
        };
        if !done.status.success() || done.stdout_overflow || !supported {
            return Err(Error::Reviewer(
                "Codex CLI 0.179.0 or newer with required isolation and output flags is required",
            ));
        }
    }
    Ok(true)
}
