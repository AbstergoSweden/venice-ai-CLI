use assert_cmd::Command;
use std::fs;
use tempfile::tempdir;
use toml::Value;

fn read_config(config_dir: &std::path::Path) -> Value {
    let config_path = config_dir.join("config.toml");
    let text = fs::read_to_string(config_path).unwrap();
    text.parse::<Value>().unwrap()
}

fn make_cmd(config_dir: &std::path::Path, data_dir: &std::path::Path) -> Command {
    let mut cmd = Command::new(env!("CARGO_BIN_EXE_venice"));
    cmd.env("VENICE_CONFIG_DIR", config_dir)
        .env("VENICE_DATA_DIR", data_dir);
    cmd
}

#[test]
fn config_set_and_clear_api_key() {
    let temp = tempdir().unwrap();
    let config_dir = temp.path().join("config");
    let data_dir = temp.path().join("data");
    fs::create_dir_all(&config_dir).unwrap();
    fs::create_dir_all(&data_dir).unwrap();

    let mut cmd = make_cmd(&config_dir, &data_dir);
    cmd.args(["config", "set", "api_key", "test-key"])
        .assert()
        .success();

    let cfg = read_config(&config_dir);
    let api_key = cfg.get("api_key").and_then(|v| v.as_str());
    assert_eq!(api_key, Some("test-key"));

    let mut cmd = make_cmd(&config_dir, &data_dir);
    cmd.args(["config", "clear", "api_key"])
        .assert()
        .success();

    let cfg = read_config(&config_dir);
    let api_key = cfg.get("api_key").and_then(|v| v.as_str());
    assert!(api_key.is_none() || api_key == Some(""));
}

#[test]
fn config_sets_and_clears_nested_keys() {
    let temp = tempdir().unwrap();
    let config_dir = temp.path().join("config");
    let data_dir = temp.path().join("data");
    fs::create_dir_all(&config_dir).unwrap();
    fs::create_dir_all(&data_dir).unwrap();

    let mut cmd = make_cmd(&config_dir, &data_dir);
    cmd.args([
        "config",
        "set",
        "include_venice_system_prompt",
        "false",
    ])
    .assert()
    .success();

    let mut cmd = make_cmd(&config_dir, &data_dir);
    cmd.args(["config", "set", "parallel_tool_calls", "false"])
        .assert()
        .success();

    let mut cmd = make_cmd(&config_dir, &data_dir);
    cmd.args(["config", "set", "allow_exec_tools", "true"])
        .assert()
        .success();

    let mut cmd = make_cmd(&config_dir, &data_dir);
    cmd.args(["config", "set", "allowed_exec", "example.com, api.example.com"])
        .assert()
        .success();

    let mut cmd = make_cmd(&config_dir, &data_dir);
    cmd.args(["config", "set", "max_tool_loops", "7"])
        .assert()
        .success();

    let mut cmd = make_cmd(&config_dir, &data_dir);
    cmd.args(["config", "set", "tool_exec_timeout_secs", "45"])
        .assert()
        .success();

    let mut cmd = make_cmd(&config_dir, &data_dir);
    cmd.args(["config", "set", "tool_result_max_bytes", "4096"])
        .assert()
        .success();

    let cfg = read_config(&config_dir);
    let vp = cfg
        .get("venice_parameters")
        .and_then(|v| v.as_table())
        .unwrap();
    assert_eq!(
        vp.get("include_venice_system_prompt")
            .and_then(|v| v.as_bool()),
        Some(false)
    );
    assert_eq!(
        vp.get("parallel_tool_calls").and_then(|v| v.as_bool()),
        Some(false)
    );

    let tp = cfg.get("tool_policy").and_then(|v| v.as_table()).unwrap();
    assert_eq!(
        tp.get("allow_exec_tools").and_then(|v| v.as_bool()),
        Some(true)
    );
    let allowed = tp
        .get("allowed_exec")
        .and_then(|v| v.as_array())
        .unwrap();
    let allowed: Vec<_> = allowed
        .iter()
        .filter_map(|v| v.as_str().map(|s| s.to_string()))
        .collect();
    assert_eq!(allowed, vec!["example.com", "api.example.com"]);

    let max_tool_loops = cfg.get("max_tool_loops").and_then(|v| v.as_integer());
    assert_eq!(max_tool_loops, Some(7));
    let timeout = cfg
        .get("tool_exec_timeout_secs")
        .and_then(|v| v.as_integer());
    assert_eq!(timeout, Some(45));
    let max_bytes = cfg
        .get("tool_result_max_bytes")
        .and_then(|v| v.as_integer());
    assert_eq!(max_bytes, Some(4096));

    let mut cmd = make_cmd(&config_dir, &data_dir);
    cmd.args(["config", "clear", "allowed_exec"])
        .assert()
        .success();

    let mut cmd = make_cmd(&config_dir, &data_dir);
    cmd.args(["config", "clear", "include_venice_system_prompt"])
        .assert()
        .success();

    let mut cmd = make_cmd(&config_dir, &data_dir);
    cmd.args(["config", "clear", "parallel_tool_calls"])
        .assert()
        .success();

    let mut cmd = make_cmd(&config_dir, &data_dir);
    cmd.args(["config", "clear", "allow_exec_tools"])
        .assert()
        .success();

    let mut cmd = make_cmd(&config_dir, &data_dir);
    cmd.args(["config", "clear", "max_tool_loops"])
        .assert()
        .success();

    let mut cmd = make_cmd(&config_dir, &data_dir);
    cmd.args(["config", "clear", "tool_exec_timeout_secs"])
        .assert()
        .success();

    let mut cmd = make_cmd(&config_dir, &data_dir);
    cmd.args(["config", "clear", "tool_result_max_bytes"])
        .assert()
        .success();

    let cfg = read_config(&config_dir);
    let vp = cfg
        .get("venice_parameters")
        .and_then(|v| v.as_table())
        .unwrap();
    assert_eq!(
        vp.get("include_venice_system_prompt")
            .and_then(|v| v.as_bool()),
        Some(true)
    );
    assert_eq!(
        vp.get("parallel_tool_calls").and_then(|v| v.as_bool()),
        Some(true)
    );

    let tp = cfg.get("tool_policy").and_then(|v| v.as_table()).unwrap();
    assert_eq!(
        tp.get("allow_exec_tools").and_then(|v| v.as_bool()),
        Some(false)
    );
    let allowed_len = tp
        .get("allowed_exec")
        .and_then(|v| v.as_array())
        .map(|arr| arr.len())
        .unwrap_or(0);
    assert_eq!(allowed_len, 0);

    assert_eq!(cfg.get("max_tool_loops").and_then(|v| v.as_integer()), Some(12));
    assert_eq!(
        cfg.get("tool_exec_timeout_secs")
            .and_then(|v| v.as_integer()),
        Some(30)
    );
    assert_eq!(
        cfg.get("tool_result_max_bytes")
            .and_then(|v| v.as_integer()),
        Some(32 * 1024)
    );
}
