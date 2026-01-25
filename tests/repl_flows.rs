use assert_cmd::Command;
use predicates::str::contains;
use rusqlite::Connection;
use std::fs;
use tempfile::tempdir;

#[test]
fn repl_slash_commands_work() {
    let temp = tempdir().unwrap();
    let config_dir = temp.path().join("config");
    let data_dir = temp.path().join("data");
    fs::create_dir_all(&config_dir).unwrap();
    fs::create_dir_all(&data_dir).unwrap();

    let mut cmd = Command::new(env!("CARGO_BIN_EXE_venice"));
    cmd.env("VENICE_CONFIG_DIR", &config_dir)
        .env("VENICE_DATA_DIR", &data_dir)
        .env("VENICE_API_KEY", "dummy")
        .arg("repl")
        .arg("--fresh")
        .write_stdin("/tools on\n/init\n/exit\n");

    cmd.assert()
        .success()
        .stdout(contains("Venice REPL"))
        .stdout(contains("Tool loop enabled"))
        .stdout(contains("New conversation"));
}

#[test]
fn repl_persists_messages_to_cache() {
    let temp = tempdir().unwrap();
    let config_dir = temp.path().join("config");
    let data_dir = temp.path().join("data");
    fs::create_dir_all(&config_dir).unwrap();
    fs::create_dir_all(&data_dir).unwrap();

    let mut cmd = Command::new(env!("CARGO_BIN_EXE_venice"));
    cmd.env("VENICE_CONFIG_DIR", &config_dir)
        .env("VENICE_DATA_DIR", &data_dir)
        .env("VENICE_API_KEY", "dummy")
        .arg("repl")
        .write_stdin("/init\n/exit\n");

    let output = cmd.output().unwrap();
    assert!(output.status.success());
    let stdout = String::from_utf8_lossy(&output.stdout);
    assert!(stdout.contains("New conversation"));

    // Now we know exactly where it is because we forced it via env
    let db_path = data_dir.join("cache.db");

    assert!(db_path.exists(), "cache.db should exist at {:?}", db_path);

    let conn = Connection::open(db_path).unwrap();
    let count: i64 = conn
        .query_row("SELECT count(*) FROM conversations", [], |row| row.get(0))
        .unwrap();

    assert!(
        count >= 1,
        "Expected at least 1 conversation in DB, found {}",
        count
    );
}

#[test]
fn repl_character_use_validation() {
    let temp = tempdir().unwrap();
    let config_dir = temp.path().join("config");
    let data_dir = temp.path().join("data");
    fs::create_dir_all(&config_dir).unwrap();
    fs::create_dir_all(&data_dir).unwrap();

    let mut cmd = Command::new(env!("CARGO_BIN_EXE_venice"));
    cmd.env("VENICE_CONFIG_DIR", &config_dir)
        .env("VENICE_DATA_DIR", &data_dir)
        .env("VENICE_API_KEY", "dummy")
        .arg("repl")
        .write_stdin("/character use\n/exit\n");

    cmd.assert()
        .success()
        .stdout(contains("Usage: /character use <slug>"));
}

#[test]
fn repl_system_prompt_is_session_only_until_saved() {
    let temp = tempdir().unwrap();
    let config_dir = temp.path().join("config");
    let data_dir = temp.path().join("data");
    fs::create_dir_all(&config_dir).unwrap();
    fs::create_dir_all(&data_dir).unwrap();

    let mut cmd = Command::new(env!("CARGO_BIN_EXE_venice"));
    cmd.env("VENICE_CONFIG_DIR", &config_dir)
        .env("VENICE_DATA_DIR", &data_dir)
        .env("VENICE_API_KEY", "dummy")
        .arg("repl")
        .write_stdin("/system_prompt hello\n/exit\n");

    let output = cmd.output().unwrap();
    assert!(output.status.success());

    let config_path = config_dir.join("config.toml");
    let config_text = fs::read_to_string(config_path).unwrap();
    assert!(
        !config_text.contains("system_prompt = \"hello\""),
        "system_prompt should not be persisted without save"
    );

    let mut cmd = Command::new(env!("CARGO_BIN_EXE_venice"));
    cmd.env("VENICE_CONFIG_DIR", &config_dir)
        .env("VENICE_DATA_DIR", &data_dir)
        .env("VENICE_API_KEY", "dummy")
        .arg("repl")
        .write_stdin("/system_prompt hello\n/system_prompt save\n/exit\n");

    let output = cmd.output().unwrap();
    assert!(output.status.success());

    let config_text = fs::read_to_string(config_dir.join("config.toml")).unwrap();
    assert!(
        config_text.contains("system_prompt = \"hello\""),
        "system_prompt should be persisted after save"
    );
}

#[test]
fn repl_resumes_latest_conversation_by_default() {
    let temp = tempdir().unwrap();
    let config_dir = temp.path().join("config");
    let data_dir = temp.path().join("data");
    fs::create_dir_all(&config_dir).unwrap();
    fs::create_dir_all(&data_dir).unwrap();

    let mut cmd = Command::new(env!("CARGO_BIN_EXE_venice"));
    cmd.env("VENICE_CONFIG_DIR", &config_dir)
        .env("VENICE_DATA_DIR", &data_dir)
        .env("VENICE_API_KEY", "dummy")
        .arg("repl")
        .write_stdin("/init\n/exit\n");

    let output = cmd.output().unwrap();
    assert!(output.status.success());
    let stdout = String::from_utf8_lossy(&output.stdout);
    let convo_id = stdout
        .lines()
        .find_map(|line| line.strip_prefix("New conversation: "))
        .expect("expected New conversation output")
        .trim()
        .to_string();

    let mut cmd = Command::new(env!("CARGO_BIN_EXE_venice"));
    cmd.env("VENICE_CONFIG_DIR", &config_dir)
        .env("VENICE_DATA_DIR", &data_dir)
        .env("VENICE_API_KEY", "dummy")
        .arg("repl")
        .write_stdin("/exit\n");

    cmd.assert()
        .success()
        .stdout(contains(format!("Resumed conversation: {convo_id}")));
}
