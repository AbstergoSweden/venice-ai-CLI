use assert_cmd::Command;
use serde_json::Value;
use std::fs;
use tempfile::tempdir;

fn create_convo(config_dir: &std::path::Path, data_dir: &std::path::Path) -> String {
    fs::create_dir_all(config_dir).unwrap();
    fs::create_dir_all(data_dir).unwrap();

    let mut cmd = Command::new(env!("CARGO_BIN_EXE_venice"));
    cmd.env("VENICE_CONFIG_DIR", config_dir)
        .env("VENICE_DATA_DIR", data_dir)
        .env("VENICE_API_KEY", "dummy")
        .arg("repl")
        .arg("--fresh")
        .write_stdin("/exit\n");

    let output = cmd.output().unwrap();
    assert!(output.status.success());
    let stdout = String::from_utf8_lossy(&output.stdout);
    stdout
        .lines()
        .rev()
        .find_map(|line| line.strip_prefix("New conversation: "))
        .expect("expected New conversation output")
        .trim()
        .to_string()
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
