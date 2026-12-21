use super::Check;
use crate::app::AppConfig;
use crate::error::Error;
use crate::store::SCHEMA_VERSION;
use rusqlite::{Connection, OpenFlags, OptionalExtension};
use std::io;
use std::os::unix::ffi::OsStrExt;
use std::path::Path;

pub(super) async fn check(config: &AppConfig) -> (Check, bool) {
    let db = config.paths.db();
    match stat_exists(&db).await {
        Ok(false) => (Check::pass("schema: ok \u{2014} no database yet"), false),
        Ok(true) => open(&db).await,
        Err(error) => (
            Check::fail(format!("schema: {}: {error}", db.display())),
            false,
        ),
    }
}

async fn open(db: &Path) -> (Check, bool) {
    match read_version(db).await {
        Ok((version, rejected)) => (classified(version), rejected),
        Err(error) => (
            Check::fail(format!("schema: {}: {error}", db.display())),
            false,
        ),
    }
}

fn classified(version: i64) -> Check {
    match version {
        SCHEMA_VERSION => Check::pass("schema: ok"),
        found if (0..SCHEMA_VERSION).contains(&found) => {
            Check::fail(format!("schema: {}", Error::SchemaOutdated(found)))
        }
        newer => Check::fail(format!("schema: {}", Error::SchemaVersion(newer))),
    }
}

async fn read_version(db: &Path) -> Result<(i64, bool), Error> {
    let db = db.to_path_buf();
    tokio::task::spawn_blocking(move || query_version(&db)).await?
}

// immutable=1 ignores a committed WAL and is the only read-only open that does not create -shm.
fn query_version(db: &Path) -> Result<(i64, bool), Error> {
    let flags = OpenFlags::SQLITE_OPEN_READ_ONLY
        | OpenFlags::SQLITE_OPEN_URI
        | OpenFlags::SQLITE_OPEN_NO_MUTEX;
    let conn = Connection::open_with_flags(sqlite_uri(db, !wal_present(db)?), flags)?;
    let version = conn.pragma_query_value(None, "user_version", |row| row.get(0))?;
    let rejected = version == SCHEMA_VERSION && last_rejection(&conn)?;
    Ok((version, rejected))
}

fn last_rejection(conn: &Connection) -> Result<bool, Error> {
    if !conn.table_exists(None, "runs")? {
        return Ok(false);
    }
    let sql = "SELECT failure_detail FROM runs WHERE state IN ('succeeded','failed')
        ORDER BY id DESC LIMIT 1";
    let raw: Option<String> = conn.query_row(sql, [], |r| r.get(0)).optional()?.flatten();
    Ok(raw
        .as_deref()
        .and_then(|text| serde_json::from_str(text).ok())
        .is_some_and(|detail| crate::agent::envelope::cursor_rejection(&detail)))
}

fn wal_present(db: &Path) -> Result<bool, Error> {
    let mut name = db.as_os_str().to_os_string();
    name.push("-wal");
    match std::fs::metadata(name) {
        Ok(_) => Ok(true),
        Err(error) if error.kind() == io::ErrorKind::NotFound => Ok(false),
        Err(error) => Err(Error::io("read the database wal")(error)),
    }
}

fn sqlite_uri(path: &Path, immutable: bool) -> String {
    let mut uri = String::from("file:");
    for &byte in path.as_os_str().as_bytes() {
        match byte {
            b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'/' | b'.' | b'_' | b'-' => {
                uri.push(char::from(byte));
            }
            _ => {
                const HEX: &[u8; 16] = b"0123456789ABCDEF";
                uri.push('%');
                uri.push(char::from(HEX[usize::from(byte >> 4)]));
                uri.push(char::from(HEX[usize::from(byte & 0x0f)]));
            }
        }
    }
    uri.push_str("?mode=ro");
    if immutable {
        uri.push_str("&immutable=1");
    }
    uri
}

async fn stat_exists(path: &Path) -> io::Result<bool> {
    let path = path.to_path_buf();
    tokio::task::spawn_blocking(move || match std::fs::metadata(&path) {
        Ok(_) => Ok(true),
        Err(error) if error.kind() == io::ErrorKind::NotFound => Ok(false),
        Err(error) => Err(error),
    })
    .await
    .map_err(io::Error::other)?
}
