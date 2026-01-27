use crate::api::chat::{Message, Role, Usage};
use anyhow::{Context, Result};
use chrono::{DateTime, Utc};
use rusqlite::{params, Connection};
use serde::Serialize;
use serde_json::Value;
use uuid::Uuid;

const SCHEMA_VERSION: i32 = 4;

pub struct Cache {
    conn: Connection,
}

fn has_column(conn: &Connection, table: &str, column: &str) -> Result<bool> {
    let mut stmt = conn.prepare(&format!("PRAGMA table_info({table})"))?;
    let mut rows = stmt.query([])?;
    while let Some(row) = rows.next()? {
        let name: String = row.get(1)?;
        if name == column {
            return Ok(true);
        }
    }
    Ok(false)
}

fn add_column_if_missing(conn: &Connection, table: &str, column_def: &str) -> Result<()> {
    let column = column_def
        .split_whitespace()
        .next()
        .unwrap_or("")
        .to_string();
    if has_column(conn, table, &column)? {
        return Ok(());
    }
    conn.execute(&format!("ALTER TABLE {table} ADD COLUMN {column_def}"), [])?;
    Ok(())
}

fn has_table(conn: &Connection, table: &str) -> Result<bool> {
    let exists: i64 = conn.query_row(
        "SELECT EXISTS(SELECT 1 FROM sqlite_master WHERE type='table' AND name=?1)",
        [table],
        |row| row.get(0),
    )?;
    Ok(exists == 1)
}

#[derive(Debug, Clone, Serialize)]
pub struct ConversationSummary {
    pub id: String,
    pub title: String,
    pub created_at: String,
    pub model: Option<String>,
    pub character_slug: Option<String>,
    pub message_count: i64,
}

#[derive(Debug, Clone, Serialize)]
pub struct ConversationRecord {
    pub id: String,
    pub title: String,
    pub created_at: String,
    pub model: Option<String>,
    pub parameters_json: Option<String>,
    pub character_slug: Option<String>,
}

#[derive(Debug, Clone, Default)]
pub struct ModelStats {
    pub model: String,
    pub request_count: i64,
    pub error_count: i64,
    pub total_latency_ms: i64,
    pub avg_latency_ms: f64,
    pub prompt_tokens: i64,
    pub completion_tokens: i64,
    pub total_tokens: i64,
    pub cached_tokens: i64,
    pub cache_creation_input_tokens: i64,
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

            CREATE TABLE IF NOT EXISTS model_stats (
              model TEXT PRIMARY KEY,
              request_count INTEGER NOT NULL,
              error_count INTEGER NOT NULL,
              total_latency_ms INTEGER NOT NULL,
              prompt_tokens INTEGER NOT NULL,
              completion_tokens INTEGER NOT NULL,
              total_tokens INTEGER NOT NULL,
              cached_tokens INTEGER NOT NULL,
              cache_creation_input_tokens INTEGER NOT NULL,
              updated_at TEXT NOT NULL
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
            let detected = self.detect_schema_version()?;
            self.set_schema_version(detected)?;
            if detected < SCHEMA_VERSION {
                self.run_migrations(detected)?;
            }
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
                match self
                    .conn
                    .query_row("SELECT version FROM schema_info", [], |row| row.get(0))
                {
                    Ok(version) => Ok(version),
                    Err(_) => Ok(0), // If no version row exists, treat as version 0
                }
            }
            _ => Ok(0), // If table doesn't exist, treat as version 0
        }
    }

    fn set_schema_version(&self, version: i32) -> Result<()> {
        self.conn.execute("DELETE FROM schema_info", [])?;
        self.conn.execute(
            "INSERT INTO schema_info (version) VALUES (?)",
            [version],
        )?;
        Ok(())
    }

    fn run_migrations(&self, from_version: i32) -> Result<()> {
        let tx = self.conn.unchecked_transaction()?;

        if from_version < 2 {
            add_column_if_missing(&tx, "conversations", "model TEXT")?;
            add_column_if_missing(&tx, "conversations", "parameters_json TEXT")?;
            add_column_if_missing(&tx, "conversations", "character_slug TEXT")?;
            tx.execute("DELETE FROM schema_info", [])?;
            tx.execute("INSERT INTO schema_info (version) VALUES (?)", [2])?;
        }

        if from_version < 3 {
            add_column_if_missing(&tx, "messages", "tool_calls_json TEXT")?;
            tx.execute("DELETE FROM schema_info", [])?;
            tx.execute("INSERT INTO schema_info (version) VALUES (?)", [3])?;
        }

        if from_version < 4 {
            tx.execute(
                "CREATE TABLE IF NOT EXISTS model_stats (
                  model TEXT PRIMARY KEY,
                  request_count INTEGER NOT NULL,
                  error_count INTEGER NOT NULL,
                  total_latency_ms INTEGER NOT NULL,
                  prompt_tokens INTEGER NOT NULL,
                  completion_tokens INTEGER NOT NULL,
                  total_tokens INTEGER NOT NULL,
                  cached_tokens INTEGER NOT NULL,
                  cache_creation_input_tokens INTEGER NOT NULL,
                  updated_at TEXT NOT NULL
                )",
                [],
            )?;
            tx.execute("DELETE FROM schema_info", [])?;
            tx.execute("INSERT INTO schema_info (version) VALUES (?)", [4])?;
        }

        tx.commit()?;
        Ok(())
    }

    fn detect_schema_version(&self) -> Result<i32> {
        let mut version = 1;
        if has_column(&self.conn, "conversations", "model")?
            && has_column(&self.conn, "conversations", "parameters_json")?
            && has_column(&self.conn, "conversations", "character_slug")?
        {
            version = 2;
        }

        if version >= 2 && has_column(&self.conn, "messages", "tool_calls_json")? {
            version = 3;
        }

        if version >= 3 && has_table(&self.conn, "model_stats")? {
            version = 4;
        }
        Ok(version)
    }

    pub fn clear_all(&mut self) -> Result<()> {
        self.conn.execute_batch(
            r#"
            DELETE FROM messages;
            DELETE FROM conversations;
            DELETE FROM models_cache;
            DELETE FROM characters_cache;
            DELETE FROM model_stats;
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

    pub fn stats_record(
        &self,
        model: &str,
        usage: Option<&Usage>,
        latency_ms: u128,
        ok: bool,
    ) -> Result<()> {
        let prompt_tokens = usage.map(|u| u.prompt_tokens).unwrap_or(0);
        let completion_tokens = usage.map(|u| u.completion_tokens).unwrap_or(0);
        let total_tokens = usage.map(|u| u.total_tokens).unwrap_or(0);
        let cached_tokens = usage
            .and_then(|u| u.prompt_tokens_details.as_ref())
            .and_then(|d| d.cached_tokens)
            .unwrap_or(0);
        let cache_creation_input_tokens = usage
            .and_then(|u| u.prompt_tokens_details.as_ref())
            .and_then(|d| d.cache_creation_input_tokens)
            .unwrap_or(0);
        let now = Utc::now().to_rfc3339();
        let error_count = if ok { 0 } else { 1 };

        self.conn.execute(
            "INSERT INTO model_stats (
                model,
                request_count,
                error_count,
                total_latency_ms,
                prompt_tokens,
                completion_tokens,
                total_tokens,
                cached_tokens,
                cache_creation_input_tokens,
                updated_at
            ) VALUES (?1, 1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9)
            ON CONFLICT(model) DO UPDATE SET
                request_count = request_count + 1,
                error_count = error_count + excluded.error_count,
                total_latency_ms = total_latency_ms + excluded.total_latency_ms,
                prompt_tokens = prompt_tokens + excluded.prompt_tokens,
                completion_tokens = completion_tokens + excluded.completion_tokens,
                total_tokens = total_tokens + excluded.total_tokens,
                cached_tokens = cached_tokens + excluded.cached_tokens,
                cache_creation_input_tokens = cache_creation_input_tokens + excluded.cache_creation_input_tokens,
                updated_at = excluded.updated_at",
            params![
                model,
                error_count,
                latency_ms as i64,
                prompt_tokens,
                completion_tokens,
                total_tokens,
                cached_tokens,
                cache_creation_input_tokens,
                now
            ],
        )?;
        Ok(())
    }

    pub fn stats_list(&self) -> Result<Vec<ModelStats>> {
        let mut stmt = self.conn.prepare(
            "SELECT model, request_count, error_count, total_latency_ms, prompt_tokens, completion_tokens,
                    total_tokens, cached_tokens, cache_creation_input_tokens
             FROM model_stats
             ORDER BY model ASC",
        )?;
        let rows = stmt.query_map([], |row| {
            Ok(ModelStats {
                model: row.get(0)?,
                request_count: row.get(1)?,
                error_count: row.get(2)?,
                total_latency_ms: row.get(3)?,
                avg_latency_ms: 0.0,
                prompt_tokens: row.get(4)?,
                completion_tokens: row.get(5)?,
                total_tokens: row.get(6)?,
                cached_tokens: row.get(7)?,
                cache_creation_input_tokens: row.get(8)?,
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

#[cfg(test)]
mod tests {
    use super::*;
    use tempfile::tempdir;
    use crate::config::ConfigPaths;

    #[test]
    fn test_schema_migration_v1_to_v4() -> Result<()> {
        let tmp_dir = tempdir()?;
        let db_path = tmp_dir.path().join("cache.db");
        
        let paths = ConfigPaths {
            config_file: tmp_dir.path().join("config.toml"),
            data_dir: tmp_dir.path().to_path_buf(),
        };

        // 1. Manually create a "v1" database (conversations without model column)
        {
            let conn = Connection::open(&db_path)?;
            
            // Create v1 tables
            conn.execute(
                "CREATE TABLE conversations (
                  id TEXT PRIMARY KEY,
                  title TEXT NOT NULL,
                  created_at TEXT NOT NULL
                )",
                [],
            )?;
            
            conn.execute(
                 "CREATE TABLE messages (
                  id INTEGER PRIMARY KEY AUTOINCREMENT,
                  conversation_id TEXT NOT NULL,
                  role TEXT NOT NULL,
                  content_json TEXT,
                  name TEXT,
                  tool_call_id TEXT,
                  created_at TEXT NOT NULL,
                  FOREIGN KEY(conversation_id) REFERENCES conversations(id)
                )",
                [],
            )?;
        }

        // 2. Open Cache - this triggers ensure_schema -> maybe_migrate_schema
        // This will:
        // - Create schema_info (empty)
        // - Create model_stats (empty)
        // - Run detect_schema_version
        // - Should detect v1 (because conversations.model is missing)
        // - Run migrations v1 -> v4
        let cache = Cache::open(&paths)?;

        // 3. Verify columns exist
        let mut stmt = cache.conn.prepare("PRAGMA table_info(conversations)")?;
        let rows = stmt.query_map([], |row| {
            let name: String = row.get(1)?;
            Ok(name)
        })?;
        
        let cols: Vec<String> = rows.collect::<Result<_, _>>()?;
        assert!(cols.contains(&"model".to_string()), "conversations.model missing");
        assert!(cols.contains(&"parameters_json".to_string()), "conversations.parameters_json missing");
        
        // Verify messages columns
        let mut stmt = cache.conn.prepare("PRAGMA table_info(messages)")?;
        let rows = stmt.query_map([], |row| {
             let name: String = row.get(1)?;
             Ok(name)
        })?;
         let cols: Vec<String> = rows.collect::<Result<_, _>>()?;
         assert!(cols.contains(&"tool_calls_json".to_string()), "messages.tool_calls_json missing");

        // Verify model_stats exists
        let exists: i64 = cache.conn.query_row(
            "SELECT EXISTS(SELECT 1 FROM sqlite_master WHERE type='table' AND name='model_stats')",
            [],
            |r| r.get(0)
        )?;
        assert_eq!(exists, 1, "model_stats table missing");
        
        // Verify version is now 4
        let version: i32 = cache.conn.query_row(
            "SELECT version FROM schema_info",
            [],
            |r| r.get(0)
        )?;
        assert_eq!(version, 4, "schema version should be 4");

        Ok(())
    }
}
