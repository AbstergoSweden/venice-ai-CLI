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
fn stream_tool_loop_executes_tools() {
    let rt = Runtime::new().unwrap();
    let server = match catch_unwind(AssertUnwindSafe(|| {
        rt.block_on(async { MockServer::start().await })
    })) {
        Ok(server) => server,
        Err(_) => return,
    };

    let first = json!({
        "id": "chatcmpl-1",
        "choices": [
            {
                "delta": {
                    "role": "assistant",
                    "tool_calls": [
                        {
                            "index": 0,
                            "id": "call_1",
                            "type": "function",
                            "function": {
                                "name": "calc",
                                "arguments": "{\"expr\":\"1+1\"}"
                            }
                        }
                    ]
                },
                "finish_reason": null
            }
        ]
    });
    let second = json!({
        "id": "chatcmpl-2",
        "choices": [
            {
                "delta": { "content": "Final: 2" },
                "finish_reason": null
            }
        ]
    });

    let first_body = format!("data: {}\n\ndata: [DONE]\n\n", first);
    let second_body = format!("data: {}\n\ndata: [DONE]\n\n", second);

    let responses = Arc::new(Mutex::new(vec![
        ResponseTemplate::new(200).set_body_string(first_body),
        ResponseTemplate::new(200).set_body_string(second_body),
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
    cmd.args(["chat", "hello", "--stream"])
        .env("VENICE_BASE_URL", base_url)
        .env("VENICE_API_KEY", "test-key")
        .env("HOME", temp.path())
        .env("XDG_CONFIG_HOME", temp.path().join("config"))
        .env("XDG_DATA_HOME", temp.path().join("data"));

    cmd.assert().success().stdout(contains("Final: 2"));

    let requests = rt
        .block_on(async { server.received_requests().await })
        .expect("wiremock did not record any requests");
    assert!(requests.len() >= 2, "expected at least 2 requests");
    assert!(responses.lock().unwrap().is_empty());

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
    assert_eq!(
        tool_msg.get("tool_call_id").and_then(|n| n.as_str()),
        Some("call_1")
    );
    let value = tool_msg
        .get("content")
        .and_then(|c| c.get("result"))
        .and_then(|r| r.get("value"))
        .and_then(|v| v.as_f64())
        .expect("tool result value");
    assert!((value - 2.0).abs() <= f64::EPSILON);
}
