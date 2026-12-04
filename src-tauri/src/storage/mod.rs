//! Layer 7: optional local persistence.
//!
//! Only analysis metadata (the serialized `DependencyGraph`) is cached. No
//! source contents, credentials or secrets are ever written. The cache lives
//! in the platform application-data directory and is never required for the
//! analysis engine to work.

use std::fs;
use std::path::Path;
use std::sync::Mutex;

use chrono::Utc;
use rusqlite::{Connection, OptionalExtension, TransactionBehavior};

use crate::error::AppError;
use crate::graph::DependencyGraph;

pub const SCHEMA_VERSION: i64 = 1;

/// Replaceable persistence boundary. The rest of the app depends on this trait,
/// not on SQLite.
pub trait AnalysisStore: Send + Sync {
    fn put(&self, key: &str, graph: &DependencyGraph) -> Result<(), AppError>;
    fn get(&self, key: &str) -> Result<Option<DependencyGraph>, AppError>;
    fn clear(&self) -> Result<(), AppError>;
    fn version(&self) -> Result<i64, AppError>;
}

pub struct SqliteStore {
    connection: Mutex<Connection>,
}

impl SqliteStore {
    pub fn open(path: &Path) -> Result<Self, AppError> {
        if let Some(parent) = path.parent() {
            fs::create_dir_all(parent)
                .map_err(|error| AppError::Scan(format!("cache directory: {error}")))?;
        }
        let mut connection = Connection::open(path)
            .map_err(|error| AppError::Scan(format!("cache database: {error}")))?;
        migrate(&mut connection)?;
        Ok(Self {
            connection: Mutex::new(connection),
        })
    }
}

/// Idempotent, forward-only migration. A newer unknown schema version is
/// rejected rather than silently downgraded or overwritten.
fn migrate(connection: &mut Connection) -> Result<(), AppError> {
    let version: i64 = connection
        .pragma_query_value(None, "user_version", |row| row.get(0))
        .map_err(|error| AppError::Scan(format!("cache version read: {error}")))?;

    if version > SCHEMA_VERSION {
        return Err(AppError::Scan(format!(
            "cache schema version {version} is newer than supported version {SCHEMA_VERSION}"
        )));
    }

    if version == 0 {
        let transaction = connection
            .transaction_with_behavior(TransactionBehavior::Immediate)
            .map_err(|error| AppError::Scan(format!("cache migration: {error}")))?;
        transaction
            .execute_batch(
                "CREATE TABLE IF NOT EXISTS analysis_cache (
                     root_key TEXT PRIMARY KEY NOT NULL,
                     payload TEXT NOT NULL,
                     created_at TEXT NOT NULL,
                     schema_version INTEGER NOT NULL
                 );
                 CREATE INDEX IF NOT EXISTS analysis_cache_created_at
                     ON analysis_cache(created_at);",
            )
            .map_err(|error| AppError::Scan(format!("cache schema: {error}")))?;
        transaction
            .pragma_update(None, "user_version", SCHEMA_VERSION)
            .map_err(|error| AppError::Scan(format!("cache version write: {error}")))?;
        transaction
            .commit()
            .map_err(|error| AppError::Scan(format!("cache migration commit: {error}")))?;
    }

    Ok(())
}

impl AnalysisStore for SqliteStore {
    fn put(&self, key: &str, graph: &DependencyGraph) -> Result<(), AppError> {
        let payload = serde_json::to_string(graph)
            .map_err(|error| AppError::Scan(format!("cache serialization: {error}")))?;
        let connection = self.connection.lock().unwrap();
        connection
            .execute(
                "INSERT INTO analysis_cache (root_key, payload, created_at, schema_version)
                 VALUES (?1, ?2, ?3, ?4)
                 ON CONFLICT(root_key) DO UPDATE SET
                     payload = excluded.payload,
                     created_at = excluded.created_at,
                     schema_version = excluded.schema_version",
                rusqlite::params![key, payload, Utc::now().to_rfc3339(), SCHEMA_VERSION],
            )
            .map_err(|error| AppError::Scan(format!("cache write: {error}")))?;
        Ok(())
    }

    fn get(&self, key: &str) -> Result<Option<DependencyGraph>, AppError> {
        let connection = self.connection.lock().unwrap();
        let payload: Option<String> = connection
            .query_row(
                "SELECT payload FROM analysis_cache WHERE root_key = ?1",
                rusqlite::params![key],
                |row| row.get(0),
            )
            .optional()
            .map_err(|error| AppError::Scan(format!("cache read: {error}")))?;
        match payload {
            Some(payload) => serde_json::from_str(&payload)
                .map(Some)
                .map_err(|error| AppError::Scan(format!("cache decode: {error}"))),
            None => Ok(None),
        }
    }

    fn clear(&self) -> Result<(), AppError> {
        let connection = self.connection.lock().unwrap();
        connection
            .execute("DELETE FROM analysis_cache", [])
            .map_err(|error| AppError::Scan(format!("cache clear: {error}")))?;
        Ok(())
    }

    fn version(&self) -> Result<i64, AppError> {
        let connection = self.connection.lock().unwrap();
        connection
            .pragma_query_value(None, "user_version", |row| row.get(0))
            .map_err(|error| AppError::Scan(format!("cache version read: {error}")))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::graph::AnalysisSummary;

    fn temp_db(label: &str) -> std::path::PathBuf {
        std::env::temp_dir().join(format!(
            "codeatlas-cache-test-{}-{label}-{}.db",
            std::process::id(),
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap()
                .as_nanos()
        ))
    }

    fn sample_graph() -> DependencyGraph {
        let mut graph = DependencyGraph::default();
        graph.root = "/repo".to_owned();
        graph.summary = AnalysisSummary {
            files_analyzed: 3,
            symbols: 7,
            ..AnalysisSummary::default()
        };
        graph
    }

    #[test]
    fn open_creates_versioned_schema() {
        let path = temp_db("schema");
        let store = SqliteStore::open(&path).expect("open");
        assert_eq!(store.version().unwrap(), SCHEMA_VERSION);
        let _ = fs::remove_file(path);
    }

    #[test]
    fn put_get_and_clear_roundtrip() {
        let path = temp_db("roundtrip");
        let store = SqliteStore::open(&path).expect("open");
        let graph = sample_graph();
        store.put("/repo", &graph).expect("put");
        let loaded = store.get("/repo").expect("get").expect("value");
        assert_eq!(loaded.root, graph.root);
        assert_eq!(loaded.summary.files_analyzed, 3);
        assert!(store.get("/other").unwrap().is_none());
        store.clear().expect("clear");
        assert!(store.get("/repo").unwrap().is_none());
        let _ = fs::remove_file(path);
    }

    #[test]
    fn put_replaces_existing_entry_without_duplicates() {
        let path = temp_db("replace");
        let store = SqliteStore::open(&path).expect("open");
        let mut first = sample_graph();
        first.summary.symbols = 1;
        store.put("/repo", &first).expect("put");
        let mut second = sample_graph();
        second.summary.symbols = 9;
        store.put("/repo", &second).expect("put again");
        assert_eq!(store.get("/repo").unwrap().unwrap().summary.symbols, 9);
        let connection = Connection::open(&path).unwrap();
        let count: i64 = connection
            .query_row("SELECT COUNT(*) FROM analysis_cache", [], |row| row.get(0))
            .unwrap();
        assert_eq!(count, 1);
        let _ = fs::remove_file(path);
    }

    #[test]
    fn rejects_newer_schema_version() {
        let path = temp_db("future");
        let connection = Connection::open(&path).unwrap();
        connection
            .pragma_update(None, "user_version", SCHEMA_VERSION + 1)
            .unwrap();
        drop(connection);
        assert!(SqliteStore::open(&path).is_err());
        let _ = fs::remove_file(path);
    }
}
