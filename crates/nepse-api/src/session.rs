/// Persistent session storage using SQLite.
///
/// Stores TMS authentication cookies (_rid, _aid, XSRF-TOKEN) so users
/// don't need to re-login every time.
use std::path::PathBuf;

use rusqlite::{params, Connection};
use serde::{Deserialize, Serialize};

use crate::NepseError;

/// A stored TMS session with authentication cookies.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Session {
    pub broker_id: String,
    pub username: String,
    pub rid: String,
    pub aid: String,
    pub xsrf_token: String,
    pub user_id: String,
    pub tms_session_id: String,
    pub created_at: String,
}

/// A stored client mapping linking a user to their internal TMS client ID.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Client {
    pub broker_id: String,
    pub client_member_code: String,
    pub client_id: u64,
}

/// SQLite-backed session store.
pub struct SessionStore {
    conn: Connection,
}

impl SessionStore {
    /// Open (or create) the session database at the default location:
    /// `~/.config/tez/sessions.db`
    pub fn open_default() -> Result<Self, NepseError> {
        let config_dir = dirs::config_dir()
            .ok_or_else(|| NepseError::Parse("could not determine config directory".into()))?
            .join("tez");

        std::fs::create_dir_all(&config_dir).map_err(|e| NepseError::Parse(e.to_string()))?;

        let db_path = config_dir.join("sessions.db");
        Self::open(&db_path)
    }

    /// Open (or create) the session database at a specific path.
    pub fn open(path: &PathBuf) -> Result<Self, NepseError> {
        let conn = Connection::open(path).map_err(|e| NepseError::Parse(e.to_string()))?;

        conn.execute_batch(
            "CREATE TABLE IF NOT EXISTS sessions (
                broker_id   TEXT PRIMARY KEY,
                username    TEXT NOT NULL,
                rid         TEXT NOT NULL,
                aid         TEXT NOT NULL,
                xsrf_token  TEXT NOT NULL,
                created_at  TEXT NOT NULL
            );
            
            CREATE TABLE IF NOT EXISTS clients (
                broker_id          TEXT NOT NULL,
                client_member_code TEXT NOT NULL,
                client_id          INTEGER NOT NULL,
                PRIMARY KEY (broker_id, client_member_code)
            );",
        )
        .map_err(|e| NepseError::Parse(e.to_string()))?;

        // Simple migration for new columns
        let _ = conn.execute(
            "ALTER TABLE sessions ADD COLUMN user_id TEXT DEFAULT ''",
            [],
        );
        let _ = conn.execute(
            "ALTER TABLE sessions ADD COLUMN tms_session_id TEXT DEFAULT ''",
            [],
        );

        Ok(Self { conn })
    }

    /// Save (upsert) a session for a broker.
    pub fn save_session(&self, session: &Session) -> Result<(), NepseError> {
        self.conn
            .execute(
                "INSERT INTO sessions (broker_id, username, rid, aid, xsrf_token, user_id, tms_session_id, created_at)
                 VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8)
                 ON CONFLICT(broker_id) DO UPDATE SET
                    username   = excluded.username,
                    rid        = excluded.rid,
                    aid        = excluded.aid,
                    xsrf_token = excluded.xsrf_token,
                    user_id    = excluded.user_id,
                    tms_session_id = excluded.tms_session_id,
                    created_at = excluded.created_at",
                params![
                    session.broker_id,
                    session.username,
                    session.rid,
                    session.aid,
                    session.xsrf_token,
                    session.user_id,
                    session.tms_session_id,
                    session.created_at,
                ],
            )
            .map_err(|e| NepseError::Parse(e.to_string()))?;
        Ok(())
    }

    /// Load a stored session for the given broker.
    pub fn load_session(&self, broker_id: &str) -> Result<Option<Session>, NepseError> {
        let mut stmt = self
            .conn
            .prepare(
                "SELECT broker_id, username, rid, aid, xsrf_token, user_id, tms_session_id, created_at
                 FROM sessions WHERE broker_id = ?1",
            )
            .map_err(|e| NepseError::Parse(e.to_string()))?;

        let result = stmt
            .query_row(params![broker_id], |row| {
                Ok(Session {
                    broker_id: row.get(0)?,
                    username: row.get(1)?,
                    rid: row.get(2)?,
                    aid: row.get(3)?,
                    xsrf_token: row.get(4)?,
                    user_id: row.get(5)?,
                    tms_session_id: row.get(6)?,
                    created_at: row.get(7)?,
                })
            })
            .ok();

        Ok(result)
    }

    /// Delete the stored session for a broker.
    pub fn clear_session(&self, broker_id: &str) -> Result<(), NepseError> {
        self.conn
            .execute(
                "DELETE FROM sessions WHERE broker_id = ?1",
                params![broker_id],
            )
            .map_err(|e| NepseError::Parse(e.to_string()))?;
        Ok(())
    }

    /// Save (upsert) a client mapping.
    pub fn save_client(&self, client: &Client) -> Result<(), NepseError> {
        self.conn
            .execute(
                "INSERT INTO clients (broker_id, client_member_code, client_id)
                 VALUES (?1, ?2, ?3)
                 ON CONFLICT(broker_id, client_member_code) DO UPDATE SET
                    client_id = excluded.client_id",
                params![
                    client.broker_id,
                    client.client_member_code,
                    client.client_id,
                ],
            )
            .map_err(|e| NepseError::Parse(e.to_string()))?;
        Ok(())
    }

    /// Load a client mapping by broker ID and member code.
    pub fn load_client(
        &self,
        broker_id: &str,
        client_member_code: &str,
    ) -> Result<Option<Client>, NepseError> {
        let mut stmt = self
            .conn
            .prepare(
                "SELECT broker_id, client_member_code, client_id
                 FROM clients WHERE broker_id = ?1 AND client_member_code = ?2",
            )
            .map_err(|e| NepseError::Parse(e.to_string()))?;

        let result = stmt
            .query_row(params![broker_id, client_member_code], |row| {
                Ok(Client {
                    broker_id: row.get(0)?,
                    client_member_code: row.get(1)?,
                    client_id: row.get(2)?,
                })
            })
            .ok();

        Ok(result)
    }
}
