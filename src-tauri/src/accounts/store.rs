//! Account storage using SQLite

use std::sync::Arc;
use std::path::PathBuf;
use anyhow::Result;
use rusqlite::{Connection, params, OptionalExtension};
use tracing::debug;
use crate::accounts::Account;
use crate::settings::Settings;

pub struct AccountStore {
    // `std::sync::Mutex` (not `tokio::sync::Mutex`): every accessor is a short,
    // synchronous SQLite call with no `.await` while the lock is held, and these
    // methods are invoked from async tasks (warm-up, event callbacks). A tokio
    // mutex would panic on `blocking_lock()` inside a runtime worker thread.
    conn: Arc<std::sync::Mutex<Connection>>,
    data_dir: PathBuf,
}

impl AccountStore {
    pub fn new(settings: Arc<tokio::sync::RwLock<Settings>>) -> Result<Self> {
        let data_dir = {
            let s = settings.blocking_read();
            PathBuf::from(s.accounts_data_dir())
        };
        std::fs::create_dir_all(&data_dir)?;
        
        let db_path = data_dir.join("accounts.db");
        let conn = Connection::open(&db_path)?;
        
        // Enable WAL mode for better concurrency. `PRAGMA journal_mode = WAL`
        // returns the resulting mode as a row, so it must be run with
        // `query_row` rather than `execute`.
        let mode: String = conn.query_row("PRAGMA journal_mode = WAL", [], |row| row.get(0))?;
        debug!("SQLite journal_mode = {}", mode);
        conn.execute("PRAGMA foreign_keys = ON", [])?;
        
        // Create tables
        conn.execute(
            r#"
            CREATE TABLE IF NOT EXISTS accounts (
                id TEXT PRIMARY KEY,
                name TEXT NOT NULL,
                color TEXT NOT NULL,
                emoji TEXT,
                avatar_path TEXT,
                order_index INTEGER NOT NULL,
                is_pinned INTEGER NOT NULL DEFAULT 0,
                is_muted INTEGER NOT NULL DEFAULT 0,
                zoom REAL NOT NULL DEFAULT 1.0,
                hibernation_enabled INTEGER NOT NULL DEFAULT 1,
                hibernation_timeout_minutes INTEGER NOT NULL DEFAULT 30,
                proxy TEXT,
                created_at TEXT NOT NULL,
                updated_at TEXT NOT NULL,
                last_active_at TEXT,
                session_state TEXT NOT NULL DEFAULT 'Unknown',
                unread_count INTEGER NOT NULL DEFAULT 0,
                is_in_call INTEGER NOT NULL DEFAULT 0
            )
            "#,
            [],
        )?;
        
        // Metadata table for app-level settings
        conn.execute(
            r#"
            CREATE TABLE IF NOT EXISTS metadata (
                key TEXT PRIMARY KEY,
                value TEXT NOT NULL
            )
            "#,
            [],
        )?;
        
        // Create index for ordering
        conn.execute(
            "CREATE INDEX IF NOT EXISTS idx_accounts_order ON accounts(order_index)",
            [],
        )?;
        
        let store = Self {
            conn: Arc::new(std::sync::Mutex::new(conn)),
            data_dir,
        };
        
        // Run migrations
        store.run_migrations()?;
        
        Ok(store)
    }
    
    fn run_migrations(&self) -> Result<()> {
        // TODO: Implement schema migrations
        Ok(())
    }
    
    pub fn save_account(&self, account: &Account) -> Result<()> {
        let conn = self.conn.lock().unwrap();
        conn.execute(
            r#"
            INSERT OR REPLACE INTO accounts (
                id, name, color, emoji, avatar_path, order_index,
                is_pinned, is_muted, zoom, hibernation_enabled,
                hibernation_timeout_minutes, proxy, created_at,
                updated_at, last_active_at, session_state,
                unread_count, is_in_call
            ) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11, ?12, ?13, ?14, ?15, ?16, ?17, ?18)
            "#,
            params![
                account.id,
                account.name,
                account.color,
                account.emoji,
                account.avatar_path,
                account.order,
                account.is_pinned as i32,
                account.is_muted as i32,
                account.zoom,
                account.hibernation_enabled as i32,
                account.hibernation_timeout_minutes,
                account.proxy,
                account.created_at.to_rfc3339(),
                account.updated_at.to_rfc3339(),
                account.last_active_at.map(|dt| dt.to_rfc3339()),
                format!("{:?}", account.session_state),
                account.unread_count,
                account.is_in_call as i32,
            ],
        )?;
        Ok(())
    }
    
    pub fn get_account(&self, id: &str) -> Result<Option<Account>> {
        let conn = self.conn.lock().unwrap();
        let mut stmt = conn.prepare(
            r#"
            SELECT id, name, color, emoji, avatar_path, order_index,
                   is_pinned, is_muted, zoom, hibernation_enabled,
                   hibernation_timeout_minutes, proxy, created_at,
                   updated_at, last_active_at, session_state,
                   unread_count, is_in_call
            FROM accounts WHERE id = ?1
            "#
        )?;
        
        let account = stmt.query_row(params![id], |row| self.row_to_account(row)).optional()?;
        Ok(account)
    }
    
    pub fn list_accounts(&self) -> Result<Vec<Account>> {
        let conn = self.conn.lock().unwrap();
        let mut stmt = conn.prepare(
            r#"
            SELECT id, name, color, emoji, avatar_path, order_index,
                   is_pinned, is_muted, zoom, hibernation_enabled,
                   hibernation_timeout_minutes, proxy, created_at,
                   updated_at, last_active_at, session_state,
                   unread_count, is_in_call
            FROM accounts ORDER BY order_index
            "#
        )?;
        
        let accounts = stmt.query_map([], |row| self.row_to_account(row))?
            .collect::<Result<Vec<_>, _>>()?;
        Ok(accounts)
    }
    
    pub fn delete_account(&self, id: &str) -> Result<()> {
        let conn = self.conn.lock().unwrap();
        conn.execute("DELETE FROM accounts WHERE id = ?1", params![id])?;
        Ok(())
    }
    
    pub fn next_order(&self) -> Result<i32> {
        let conn = self.conn.lock().unwrap();
        let max_order: Option<i32> = conn.query_row(
            "SELECT MAX(order_index) FROM accounts",
            [],
            |row| row.get(0),
        )?;
        Ok(max_order.unwrap_or(-1) + 1)
    }
    
    pub fn update_unread_count(&self, id: &str, count: u32) -> Result<()> {
        let conn = self.conn.lock().unwrap();
        conn.execute(
            "UPDATE accounts SET unread_count = ?1, updated_at = ?2 WHERE id = ?3",
            params![count, chrono::Utc::now().to_rfc3339(), id],
        )?;
        Ok(())
    }
    
    pub fn update_session_state(&self, id: &str, state: crate::accounts::SessionState) -> Result<()> {
        let conn = self.conn.lock().unwrap();
        conn.execute(
            "UPDATE accounts SET session_state = ?1, updated_at = ?2 WHERE id = ?3",
            params![format!("{:?}", state), chrono::Utc::now().to_rfc3339(), id],
        )?;
        Ok(())
    }
    
    pub fn set_last_active(&self, id: &str) -> Result<()> {
        let conn = self.conn.lock().unwrap();
        conn.execute(
            "UPDATE accounts SET last_active_at = ?1 WHERE id = ?2",
            params![chrono::Utc::now().to_rfc3339(), id],
        )?;
        
        // Also store in metadata for quick access
        conn.execute(
            "INSERT OR REPLACE INTO metadata (key, value) VALUES ('last_active_account', ?1)",
            params![id],
        )?;
        Ok(())
    }
    
    pub fn get_last_active(&self) -> Result<Option<String>> {
        let conn = self.conn.lock().unwrap();
        let result: Option<String> = conn.query_row(
            "SELECT value FROM metadata WHERE key = 'last_active_account'",
            [],
            |row| row.get(0),
        ).optional()?;
        Ok(result)
    }
    
    fn row_to_account(&self, row: &rusqlite::Row) -> Result<Account, rusqlite::Error> {
        let session_state_str: String = row.get(15)?;
        let session_state = match session_state_str.as_str() {
            "Connected" => crate::accounts::SessionState::Connected,
            "NeedsLogin" => crate::accounts::SessionState::NeedsLogin,
            "LoggedOut" => crate::accounts::SessionState::LoggedOut,
            "Offline" => crate::accounts::SessionState::Offline,
            "InCall" => crate::accounts::SessionState::InCall,
            _ => crate::accounts::SessionState::Unknown,
        };
        
        Ok(Account {
            id: row.get(0)?,
            name: row.get(1)?,
            color: row.get(2)?,
            emoji: row.get(3)?,
            avatar_path: row.get(4)?,
            order: row.get(5)?,
            is_pinned: row.get::<_, i32>(6)? != 0,
            is_muted: row.get::<_, i32>(7)? != 0,
            zoom: row.get(8)?,
            hibernation_enabled: row.get::<_, i32>(9)? != 0,
            hibernation_timeout_minutes: row.get(10)?,
            proxy: row.get(11)?,
            created_at: chrono::DateTime::parse_from_rfc3339(&row.get::<_, String>(12)?)
                .map(|dt| dt.with_timezone(&chrono::Utc))
                .unwrap_or_else(|_| chrono::Utc::now()),
            updated_at: chrono::DateTime::parse_from_rfc3339(&row.get::<_, String>(13)?)
                .map(|dt| dt.with_timezone(&chrono::Utc))
                .unwrap_or_else(|_| chrono::Utc::now()),
            last_active_at: row.get::<_, Option<String>>(14)?
                .and_then(|s| chrono::DateTime::parse_from_rfc3339(&s).ok())
                .map(|dt| dt.with_timezone(&chrono::Utc)),
            session_state,
            unread_count: row.get(16)?,
            is_in_call: row.get::<_, i32>(17)? != 0,
        })
    }
}