mod contract;
mod input;
mod output;
mod probe;
pub(crate) use probe::probe;

use super::{AgentOutcome, AgentRequest, FailureDetail, FailureKind, schema::Schemas, supervisor};
use crate::app::AppConfig;
use crate::error::Error;
use crate::proc::Limits;
use crate::procenv::Pairs;
use crate::store::records::Metrics;
use std::ffi::OsStr;
use tokio::time::Instant;

pub(super) const ENV: &[&str] = &[
    "PATH",
    "HOME",
    "CODEX_HOME",
    "LANG",
    "LC_ALL",
    "LC_CTYPE",
    "TMPDIR",
    "SSL_CERT_FILE",
];

pub(crate) fn environment(config: &AppConfig) -> Pairs {
    let mut vars = config.env.pick(ENV);
    vars.retain(|(k, _)| k != "HOME" && k != "CODEX_HOME");
    let home = config.paths.state_dir().join("codex");
    for key in ["CODEX_HOME", "HOME"] {
        vars.push((key.into(), home.clone().into_os_string()));
    }
    vars
}

fn failed(
    kind: FailureKind,
    message: String,
    exit_code: Option<i32>,
    metrics: Metrics,
) -> AgentOutcome {
    let detail = FailureDetail {
        message,
        exit_code,
        ..FailureDetail::default()
    };
    AgentOutcome::Failed {
        kind,
        detail,
        metrics,
    }
}

pub(super) async fn run(
    request: &AgentRequest,
    env: &Pairs,
    model: &str,
    schemas: &Schemas,
) -> AgentOutcome {
    let invoke = async {
        input::prepare(request).await?;
        if !probe(env, Some(request)).await? {
            return Ok(None);
        }
        let args = contract::args(model);
        let limits = Limits {
            stdout: 8 << 20,
            stderr: 64 << 10,
        };
        let now = Instant::now();
        let captured =
            supervisor::capture(OsStr::new("codex"), &args, env, Some(request), true, limits)
                .await
                .map_err(Error::io("run codex"))?;
        let metrics = Metrics {
            duration_ms: i64::try_from(now.elapsed().as_millis()).ok(),
            total_cost_usd: None,
        };
        Ok::<_, Error>(captured.map(|done| output::classify(&done, schemas, metrics)))
    };
    match Box::pin(invoke).await {
        Ok(Some(done)) => done,
        Ok(None) => AgentOutcome::Cancelled {
            metrics: Metrics::default(),
        },
        Err(error) => failed(
            FailureKind::CliError,
            error.to_string(),
            None,
            Metrics::default(),
        ),
    }
}
