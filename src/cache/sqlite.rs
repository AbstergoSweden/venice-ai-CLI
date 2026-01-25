use crate::api::chat::{Message, Role};
use anyhow::{Context, Result};
use chrono::{DateTime, Utc};
use rusqlite::{params, Connection};
use serde_json::Value;
use uuid::Uuid;

const SCHEMA_VERSION: i32 = 1;

pub struct Cache {
    conn: Connection,
}

#[derive(Debug, Clone)]
pub struct ConversationSummary {
    pub id: String,
    pub title: String,
    pub created_at: String,
    pub model: Option<String>,
    pub character_slug: Option<String>,
    pub message_count: i64,
}

#[derive(Debug, Clone)]
pub struct ConversationRecord {
    pub id: String,
    pub title: String,
    pub created_at: String,
    pub model: Option<String>,
    pub parameters_json: Option<String>,
    pub character_slug: Option<String>,
}

impl Cache {
    pub fn open(paths: &crate::config::ConfigPaths) -> Result<Self> {
        let db = paths.data_dir.join("cache.db");
        let conn = Connection::open(db)?;
        let c = Self { conn };
        c.ensure_schema()?;
        Ok(c)
    }

    pub fn ensure_schema(&self) -> Result<()> {
        // Create the schema_info table if it doesn't exist
        self.conn.execute_batch(
            r#"
            PRAGMA journal_mode=WAL;
            PRAGMA foreign_keys=ON;

            CREATE TABLE IF NOT EXISTS schema_info (
                version INTEGER PRIMARY KEY
            );

            CREATE TABLE IF NOT EXISTS conversations (
              id TEXT PRIMARY KEY,
              title TEXT NOT NULL,
              created_at TEXT NOT NULL,
              model TEXT,
              parameters_json TEXT,
              character_slug TEXT
            );

            CREATE TABLE IF NOT EXISTS messages (
              id INTEGER PRIMARY KEY AUTOINCREMENT,
              conversation_id TEXT NOT NULL,
              role TEXT NOT NULL,
              content_json TEXT,
              name TEXT,
              tool_call_id TEXT,
              tool_calls_json TEXT,
              created_at TEXT NOT NULL,
              FOREIGN KEY(conversation_id) REFERENCES conversations(id)
            );

            CREATE TABLE IF NOT EXISTS models_cache (
              id INTEGER PRIMARY KEY CHECK (id = 1),
              fetched_at TEXT NOT NULL,
              json TEXT NOT NULL
            );

            CREATE TABLE IF NOT EXISTS characters_cache (
              id INTEGER PRIMARY KEY CHECK (id = 1),
              fetched_at TEXT NOT NULL,
              json TEXT NOT NULL
            );
            "#,
        )?;

        // Initialize or migrate schema
        self.maybe_migrate_schema()?;

        Ok(())
    }


    fn maybe_migrate_schema(&self) -> Result<()> {
        // Get current schema version
        let current_version = self.get_current_schema_version()?;

        // If no version exists, this is a new database - initialize to current version
        if current_version == 0 {
            self.set_schema_version(SCHEMA_VERSION)?;
            return Ok(());
        }

        // If current version is less than target, run migrations
        if current_version < SCHEMA_VERSION {
            self.run_migrations(current_version)?;
        }

        Ok(())
    }

    fn get_current_schema_version(&self) -> Result<i32> {
        // Check if schema_info table exists and has a version
        let table_exists: Result<bool> = self.conn.query_row(
            "SELECT EXISTS(SELECT 1 FROM sqlite_master WHERE type='table' AND name='schema_info')",
            [],
            |row| row.get(0)
        ).map_err(|e| anyhow::anyhow!("Failed to check if schema_info table exists: {}", e));

        match table_exists {
            Ok(exists) if exists => {
                // Table exists, get the version
                match self.conn.query_row("SELECT version FROM schema_info", [], |row| row.get(0)) {
                    Ok(version) => Ok(version),
                    Err(_) => Ok(0), // If no version row exists, treat as version 0
                }
            }
            _ => Ok(0), // If table doesn't exist, treat as version 0
        }
    }

    fn set_schema_version(&self, version: i32) -> Result<()> {
        self.conn.execute(
            "INSERT OR REPLACE INTO schema_info (version) VALUES (?)",
            [version]
        )?;
        Ok(())
    }

    fn run_migrations(&self, from_version: i32) -> Result<()> {
        // For now, we just need to handle the migration from version 0 to 1
        // Version 1 includes all the current schema elements

        if from_version < 1 {
            // Version 1 includes all required tables and columns in the base schema
            self.set_schema_version(1)?;
        }

        // Future migrations would go here as we increment SCHEMA_VERSION
        // e.g., if we add version 2, 3, etc.

        Ok(())
    }

    pub fn clear_all(&mut self) -> Result<()> {
        self.conn.execute_batch(
            r#"
            DELETE FROM messages;
            DELETE FROM conversations;
            DELETE FROM models_cache;
            DELETE FROM characters_cache;
            "#,
        )?;
        Ok(())
    }

    pub fn convo_create(&self, id: Uuid, title: &str) -> Result<()> {
        let now = Utc::now().to_rfc3339();
        self.conn.execute(
            "INSERT OR IGNORE INTO conversations (id, title, created_at) VALUES (?1, ?2, ?3)",
            params![id.to_string(), title, now],
        )?;
        Ok(())
    }

    pub fn convo_upsert_meta(
        &self,
        id: Uuid,
        title: &str,
        model: Option<String>,
        parameters_json: Option<String>,
        character_slug: Option<String>,
    ) -> Result<()> {
        let now = Utc::now().to_rfc3339();
        self.conn.execute(
            "INSERT OR IGNORE INTO conversations (id, title, created_at) VALUES (?1, ?2, ?3)",
            params![id.to_string(), title, now],
        )?;
        self.conn.execute(
            "UPDATE conversations
             SET model = ?2,
                 parameters_json = ?3,
                 character_slug = ?4
             WHERE id = ?1",
            params![id.to_string(), model, parameters_json, character_slug],
        )?;
        Ok(())
    }

    pub fn convo_latest(&self) -> Result<Option<Uuid>> {
        let mut stmt = self.conn.prepare(
            "SELECT id FROM conversations ORDER BY datetime(created_at) DESC, rowid DESC LIMIT 1",
        )?;
        let mut rows = stmt.query([])?;
        if let Some(row) = rows.next()? {
            let id: String = row.get(0)?;
            Ok(Uuid::parse_str(&id).ok())
        } else {
            Ok(None)
        }
    }

    pub fn convo_list(&self) -> Result<Vec<ConversationSummary>> {
        let mut stmt = self.conn.prepare(
            "SELECT c.id, c.title, c.created_at, c.model, c.character_slug, COUNT(m.id) as message_count
             FROM conversations c
             LEFT JOIN messages m ON m.conversation_id = c.id
             GROUP BY c.id, c.title, c.created_at, c.model, c.character_slug
             ORDER BY datetime(c.created_at) DESC",
        )?;
        let rows = stmt.query_map([], |row| {
            Ok(ConversationSummary {
                id: row.get(0)?,
                title: row.get(1)?,
                created_at: row.get(2)?,
                model: row.get(3)?,
                character_slug: row.get(4)?,
                message_count: row.get(5)?,
            })
        })?;
        let mut out = vec![];
        for r in rows {
            out.push(r?);
        }
        Ok(out)
    }

    pub fn convo_get(&self, id: Uuid) -> Result<Option<ConversationRecord>> {
        let mut stmt = self.conn.prepare(
            "SELECT id, title, created_at, model, parameters_json, character_slug
             FROM conversations WHERE id = ?1",
        )?;
        let mut rows = stmt.query(params![id.to_string()])?;
        if let Some(row) = rows.next()? {
            Ok(Some(ConversationRecord {
                id: row.get(0)?,
                title: row.get(1)?,
                created_at: row.get(2)?,
                model: row.get(3)?,
                parameters_json: row.get(4)?,
                character_slug: row.get(5)?,
            }))
        } else {
            Ok(None)
        }
    }

    pub fn message_put(&self, convo: Uuid, msg: &Message) -> Result<()> {
        let now = Utc::now().to_rfc3339();
        let role = role_to_str(&msg.role);
        let content_json = msg.content.as_ref().map(|v| v.to_string());
        let tool_calls_json = match msg.tool_calls.as_ref() {
            Some(calls) => Some(serde_json::to_string(calls)?),
            None => None,
        };
        self.conn.execute(
            "INSERT INTO messages (conversation_id, role, content_json, name, tool_call_id, tool_calls_json, created_at)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7)",
            params![
                convo.to_string(),
                role,
                content_json,
                msg.name.as_deref(),
                msg.tool_call_id.as_deref(),
                tool_calls_json,
                now
            ],
        )?;
        Ok(())
    }

    pub fn convo_messages(&self, convo: Uuid) -> Result<Vec<Message>> {
        let mut stmt = self.conn.prepare(
            "SELECT role, content_json, name, tool_call_id, tool_calls_json FROM messages
             WHERE conversation_id = ?1
             ORDER BY id ASC",
        )?;
        let rows = stmt.query_map(params![convo.to_string()], |row| {
            let role: String = row.get(0)?;
            let content_json: Option<String> = row.get(1)?;
            let name: Option<String> = row.get(2)?;
            let tool_call_id: Option<String> = row.get(3)?;
            let tool_calls_json: Option<String> = row.get(4)?;

            let content = match content_json {
                Some(s) => serde_json::from_str::<Value>(&s).ok(),
                None => None,
            };
            let tool_calls = match tool_calls_json {
                Some(s) => serde_json::from_str(&s).ok(),
                None => None,
            };

            Ok(Message {
                role: str_to_role(&role),
                content,
                name,
                tool_call_id,
                tool_calls,
            })
        })?;

        let mut out = vec![];
        for r in rows {
            out.push(r?);
        }
        Ok(out)
    }

    pub fn models_put(&mut self, json: Value) -> Result<()> {
        let now = Utc::now().to_rfc3339();
        self.conn.execute(
            "INSERT INTO models_cache (id, fetched_at, json) VALUES (1, ?1, ?2)
             ON CONFLICT(id) DO UPDATE SET fetched_at=excluded.fetched_at, json=excluded.json",
            params![now, json.to_string()],
        )?;
        Ok(())
    }

    pub fn models_get(&self) -> Result<(String, Value)> {
        let mut stmt = self
            .conn
            .prepare("SELECT fetched_at, json FROM models_cache WHERE id=1")?;
        let mut rows = stmt.query([])?;
        if let Some(row) = rows.next()? {
            let at: String = row.get(0)?;
            let js: String = row.get(1)?;
            let v: Value = serde_json::from_str(&js)?;
            Ok((at, v))
        } else {
            Ok(("never".to_string(), Value::Null))
        }
    }

    pub fn models_is_stale(&self, ttl_hours: u64) -> Result<bool> {
        let (at, _) = self.models_get()?;
        if at == "never" {
            return Ok(true);
        }
        let dt = DateTime::parse_from_rfc3339(&at)
            .context("bad fetched_at")?
            .with_timezone(&Utc);
        let age = Utc::now().signed_duration_since(dt);
        if age.num_seconds() < 0 {
            return Ok(true);
        }
        Ok(age.num_hours() as u64 >= ttl_hours)
    }

    pub fn characters_put(&mut self, json: Value) -> Result<()> {
        let now = Utc::now().to_rfc3339();
        self.conn.execute(
            "INSERT INTO characters_cache (id, fetched_at, json) VALUES (1, ?1, ?2)
             ON CONFLICT(id) DO UPDATE SET fetched_at=excluded.fetched_at, json=excluded.json",
            params![now, json.to_string()],
        )?;
        Ok(())
    }

    pub fn characters_get(&self) -> Result<(String, Value)> {
        let mut stmt = self
            .conn
            .prepare("SELECT fetched_at, json FROM characters_cache WHERE id=1")?;
        let mut rows = stmt.query([])?;
        if let Some(row) = rows.next()? {
            let at: String = row.get(0)?;
            let js: String = row.get(1)?;
            let v: Value = serde_json::from_str(&js)?;
            Ok((at, v))
        } else {
            Ok(("never".to_string(), Value::Null))
        }
    }

    pub fn characters_is_stale(&self, ttl_hours: u64) -> Result<bool> {
        let (at, _) = self.characters_get()?;
        if at == "never" {
            return Ok(true);
        }
        let dt = DateTime::parse_from_rfc3339(&at)
            .context("bad fetched_at")?
            .with_timezone(&Utc);
        let age = Utc::now().signed_duration_since(dt);
        if age.num_seconds() < 0 {
            return Ok(true);
        }
        Ok(age.num_hours() as u64 >= ttl_hours)
    }
}

fn role_to_str(r: &Role) -> &'static str {
    match r {
        Role::System => "system",
        Role::Developer => "developer",
        Role::User => "user",
        Role::Assistant => "assistant",
        Role::Tool => "tool",
    }
}

fn str_to_role(s: &str) -> Role {
    match s {
        "system" => Role::System,
        "developer" => Role::Developer,
        "tool" => Role::Tool,
        "assistant" => Role::Assistant,
        _ => Role::User,
    }
}
