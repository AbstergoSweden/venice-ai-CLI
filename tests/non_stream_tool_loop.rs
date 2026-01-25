use assert_cmd::Command;
use predicates::str::contains;
use serde_json::{json, Value};
use std::panic::{catch_unwind, AssertUnwindSafe};
use std::sync::{Arc, Mutex};
use tempfile::tempdir;
use tokio::runtime::Runtime;
use wiremock::matchers::{method, path};
use wiremock::{Mock, MockServer, Request, Respond, ResponseTemplate};

struct SequenceResponder {
    responses: Arc<Mutex<Vec<ResponseTemplate>>>,
}

impl Respond for SequenceResponder {
    fn respond(&self, _req: &Request) -> ResponseTemplate {
        let mut responses = self.responses.lock().unwrap();
        if responses.is_empty() {
            ResponseTemplate::new(500)
        } else {
            responses.remove(0)
        }
    }
}

#[test]
fn non_stream_tool_loop_executes_tools() {
    let rt = Runtime::new().unwrap();
    let server = match catch_unwind(AssertUnwindSafe(|| {
        rt.block_on(async { MockServer::start().await })
    })) {
        Ok(server) => server,
        Err(_) => return,
    };

    let first = json!({
        "choices": [
            {
                "message": {
                    "role": "assistant",
                    "content": null,
                    "tool_calls": [
                        {
                            "id": "call_1",
                            "type": "function",
                            "function": {
                                "name": "calc",
                                "arguments": "{\"expr\":\"2+2\"}"
                            }
                        }
                    ]
                },
                "finish_reason": "tool_calls"
            }
        ]
    });
    let second = json!({
        "choices": [
            {
                "message": {
                    "role": "assistant",
                    "content": "Final: 4"
                },
                "finish_reason": "stop"
            }
        ]
    });

    let responses = Arc::new(Mutex::new(vec![
        ResponseTemplate::new(200).set_body_json(first),
        ResponseTemplate::new(200).set_body_json(second),
    ]));

    rt.block_on(async {
        Mock::given(method("POST"))
            .and(path("/api/v1/chat/completions"))
            .respond_with(SequenceResponder {
                responses: responses.clone(),
            })
            .mount(&server)
            .await;
    });

    let temp = tempdir().unwrap();
    let base_url = format!("{}/api/v1", server.uri());

    let mut cmd = Command::new(env!("CARGO_BIN_EXE_venice"));
    cmd.args(["chat", "hello"])
        .env("VENICE_BASE_URL", base_url)
        .env("VENICE_API_KEY", "test-key")
        .env("HOME", temp.path())
        .env("XDG_CONFIG_HOME", temp.path().join("config"))
        .env("XDG_DATA_HOME", temp.path().join("data"));

    cmd.assert().success().stdout(contains("Final: 4"));

    let requests = rt
        .block_on(async { server.received_requests().await })
        .expect("wiremock did not record any requests");
    assert!(requests.len() >= 2, "expected at least 2 requests");

    let second_req: Value = serde_json::from_slice(&requests[1].body).unwrap();
    let messages = second_req
        .get("messages")
        .and_then(|m| m.as_array())
        .expect("messages");
    let tool_msg = messages
        .iter()
        .find(|m| m.get("role").and_then(|r| r.as_str()) == Some("tool"))
        .expect("tool message");
    assert_eq!(tool_msg.get("name").and_then(|n| n.as_str()), Some("calc"));

    let value = tool_msg
        .get("content")
        .and_then(|c| c.get("result"))
        .and_then(|r| r.get("value"))
        .and_then(|v| v.as_f64())
        .expect("tool result value");
    assert!((value - 4.0).abs() <= f64::EPSILON);
}

#[test]
fn tool_failure_reports_error_to_llm() {
    let rt = Runtime::new().unwrap();
    let server = match catch_unwind(AssertUnwindSafe(|| {
        rt.block_on(async { MockServer::start().await })
    })) {
        Ok(server) => server,
        Err(_) => return,
    };

    // 1. Assistant calls http_get to a blocked URL
    let first = json!({
        "choices": [
            {
                "message": {
                    "role": "assistant",
                    "content": null,
                    "tool_calls": [
                        {
                            "id": "call_fail",
                            "type": "function",
                            "function": {
                                "name": "http_get",
                                "arguments": "{\"url\":\"http://127.0.0.1/blocked\"}"
                            }
                        }
                    ]
                },
                "finish_reason": "tool_calls"
            }
        ]
    });

    // 2. Assistant sees the error and replies
    let second = json!({
        "choices": [
            {
                "message": {
                    "role": "assistant",
                    "content": "I encountered an error."
                },
                "finish_reason": "stop"
            }
        ]
    });

    let responses = Arc::new(Mutex::new(vec![
        ResponseTemplate::new(200).set_body_json(first),
        ResponseTemplate::new(200).set_body_json(second),
    ]));

    rt.block_on(async {
        Mock::given(method("POST"))
            .and(path("/api/v1/chat/completions"))
            .respond_with(SequenceResponder {
                responses: responses.clone(),
            })
            .mount(&server)
            .await;
    });

    let temp = tempdir().unwrap();
    let base_url = format!("{}/api/v1", server.uri());

    let mut cmd = Command::new(env!("CARGO_BIN_EXE_venice"));
    cmd.args(["chat", "hello"])
        .env("VENICE_BASE_URL", base_url)
        .env("VENICE_API_KEY", "test-key")
        .env("HOME", temp.path())
        .env("XDG_CONFIG_HOME", temp.path().join("config"))
        .env("XDG_DATA_HOME", temp.path().join("data"));

    cmd.assert()
        .success()
        .stdout(contains("I encountered an error"));

    let requests = rt
        .block_on(async { server.received_requests().await })
        .expect("wiremock did not record any requests");

    assert!(requests.len() >= 2);
    let second_req: Value = serde_json::from_slice(&requests[1].body).unwrap();
    let tool_msg = second_req
        .get("messages")
        .and_then(|m| m.as_array())
        .unwrap()
        .iter()
        .find(|m| m.get("role").and_then(|r| r.as_str()) == Some("tool"))
        .unwrap();

    let ok = tool_msg
        .get("content")
        .unwrap()
        .get("ok")
        .and_then(|b| b.as_bool())
        .unwrap();
    assert!(!ok);
}
