use assert_cmd::Command;
use chrono::Utc;
use rusqlite::{params, Connection};
use serde_json::Value;
use std::fs;
use tempfile::tempdir;
use uuid::Uuid;

fn create_convo(config_dir: &std::path::Path, data_dir: &std::path::Path) -> String {
    fs::create_dir_all(config_dir).unwrap();
    fs::create_dir_all(data_dir).unwrap();

    let db_path = data_dir.join("cache.db");
    let conn = Connection::open(db_path).unwrap();
    conn.execute_batch(
        r#"
        PRAGMA journal_mode=WAL;
        PRAGMA foreign_keys=ON;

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
        "#,
    )
    .unwrap();

    let id = Uuid::new_v4().to_string();
    let now = Utc::now().to_rfc3339();
    conn.execute(
        "INSERT INTO conversations (id, title, created_at) VALUES (?1, ?2, ?3)",
        params![id, "repl", now],
    )
    .unwrap();
    id
}

#[test]
fn history_list_includes_conversation() {
    let temp = tempdir().unwrap();
    let config_dir = temp.path().join("config");
    let data_dir = temp.path().join("data");

    let convo_id = create_convo(&config_dir, &data_dir);

    let mut cmd = Command::new(env!("CARGO_BIN_EXE_venice"));
    cmd.env("VENICE_CONFIG_DIR", &config_dir)
        .env("VENICE_DATA_DIR", &data_dir)
        .arg("history")
        .arg("list");

    let output = cmd.output().unwrap();
    assert!(output.status.success());
    let stdout = String::from_utf8_lossy(&output.stdout);
    assert!(
        stdout.contains(&convo_id),
        "expected history list to include conversation id"
    );
}

#[test]
fn history_show_outputs_conversation() {
    let temp = tempdir().unwrap();
    let config_dir = temp.path().join("config");
    let data_dir = temp.path().join("data");

    let convo_id = create_convo(&config_dir, &data_dir);

    let mut cmd = Command::new(env!("CARGO_BIN_EXE_venice"));
    cmd.env("VENICE_CONFIG_DIR", &config_dir)
        .env("VENICE_DATA_DIR", &data_dir)
        .args(["history", "show", &convo_id]);

    let output = cmd.output().unwrap();
    assert!(output.status.success());
    let stdout = String::from_utf8_lossy(&output.stdout);
    assert!(stdout.contains(&format!("Conversation: {}", convo_id)));
    assert!(stdout.contains("Title: repl"));
}

#[test]
fn history_export_json_is_valid() {
    let temp = tempdir().unwrap();
    let config_dir = temp.path().join("config");
    let data_dir = temp.path().join("data");

    let convo_id = create_convo(&config_dir, &data_dir);

    let mut cmd = Command::new(env!("CARGO_BIN_EXE_venice"));
    cmd.env("VENICE_CONFIG_DIR", &config_dir)
        .env("VENICE_DATA_DIR", &data_dir)
        .args(["history", "export", &convo_id, "--format", "json"]);

    let output = cmd.output().unwrap();
    assert!(output.status.success());
    let stdout = String::from_utf8_lossy(&output.stdout);
    let parsed: Value = serde_json::from_str(&stdout).unwrap();
    let id = parsed
        .get("conversation")
        .and_then(|v| v.get("id"))
        .and_then(|v| v.as_str())
        .unwrap();
    assert_eq!(id, convo_id);
}

#[test]
fn history_export_markdown_contains_title() {
    let temp = tempdir().unwrap();
    let config_dir = temp.path().join("config");
    let data_dir = temp.path().join("data");

    let convo_id = create_convo(&config_dir, &data_dir);

    let mut cmd = Command::new(env!("CARGO_BIN_EXE_venice"));
    cmd.env("VENICE_CONFIG_DIR", &config_dir)
        .env("VENICE_DATA_DIR", &data_dir)
        .args(["history", "export", &convo_id, "--format", "md"]);

    let output = cmd.output().unwrap();
    assert!(output.status.success());
    let stdout = String::from_utf8_lossy(&output.stdout);
    assert!(stdout.contains(&format!("# Conversation {}", convo_id)));
    assert!(stdout.contains("- Title: repl"));
}
