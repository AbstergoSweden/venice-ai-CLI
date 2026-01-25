use super::{ToolHandler, ToolResult};
use crate::api::chat::{ToolFunction, ToolSpec};
use anyhow::{anyhow, Result};
use futures_util::StreamExt;
use serde_json::json;
use std::collections::HashMap;

pub fn builtins() -> (Vec<ToolSpec>, HashMap<String, ToolHandler>) {
    let mut specs = vec![];
    let mut handlers: HashMap<String, ToolHandler> = HashMap::new();

    // time_now
    specs.push(ToolSpec {
        tool_type: "function".to_string(),
        function: ToolFunction {
            name: "time_now".to_string(),
            description: Some("Get current UTC time as RFC3339.".to_string()),
            parameters: json!({"type":"object","properties":{},"additionalProperties":false}),
        },
    });
    handlers.insert("time_now".to_string(), |_, _args| {
        Box::pin(async move {
            let now = chrono::Utc::now().to_rfc3339();
            Ok(ToolResult {
                ok: true,
                result: json!({ "utc": now }),
            })
        })
    });

    // calc: basic arithmetic expression using a tiny evaluator (safe)
    specs.push(ToolSpec {
        tool_type: "function".to_string(),
        function: ToolFunction {
            name: "calc".to_string(),
            description: Some(
                "Evaluate a basic arithmetic expression with + - * / and parentheses.".to_string(),
            ),
            parameters: json!({
              "type":"object",
              "properties":{"expr":{"type":"string"}},
              "required":["expr"],
              "additionalProperties":false
            }),
        },
    });
    handlers.insert("calc".to_string(), |_, args| {
        Box::pin(async move {
            let expr = args
                .get("expr")
                .and_then(|v| v.as_str())
                .ok_or_else(|| anyhow!("missing expr"))?;
            let v = eval_expr(expr)?;
            Ok(ToolResult {
                ok: true,
                result: json!({ "value": v }),
            })
        })
    });

    // http_get: fetch URL (GET) and return status + first N chars (bounded)
    specs.push(ToolSpec {
        tool_type: "function".to_string(),
        function: ToolFunction {
            name: "http_get".to_string(),
            description: Some(
                "HTTP GET a URL and return status plus truncated body text (max 8KB).".to_string(),
            ),
            parameters: json!({
              "type":"object",
              "properties":{
                "url":{"type":"string"},
                "max_bytes":{"type":"integer","minimum":1,"maximum":8192}
              },
              "required":["url"],
              "additionalProperties":false
            }),
        },
    });
    handlers.insert("http_get".to_string(), |policy, args| {
        Box::pin(async move {
            let url = args
                .get("url")
                .and_then(|v| v.as_str())
                .ok_or_else(|| anyhow!("missing url"))?
                .to_string();
            let max_bytes = args.get("max_bytes").and_then(|v| v.as_u64()).unwrap_or(8192).min(8192) as usize;
            let parsed = reqwest::Url::parse(&url).map_err(|_| anyhow!("invalid url"))?;
            if parsed.scheme() != "http" && parsed.scheme() != "https" {
                return Err(anyhow!("unsupported scheme: {}", parsed.scheme()));
            }
            let host = parsed.host_str().ok_or_else(|| anyhow!("missing host"))?.to_string();
            if !policy.allow_exec_tools {
                return Err(anyhow!("http_get disabled by policy"));
            }
            if !is_url_allowed(&host, &url, &policy.allowed_exec) {
                return Err(anyhow!("http_get blocked by allowlist"));
            }

            let resp = reqwest::Client::new().get(url).send().await?;
            let status = resp.status().as_u16();
            let mut stream = resp.bytes_stream();
            let mut buf: Vec<u8> = Vec::new();
            while let Some(chunk) = stream.next().await {
                let chunk = chunk?;
                let remaining = max_bytes.saturating_sub(buf.len());
                if remaining == 0 {
                    break;
                }
                buf.extend_from_slice(&chunk[..chunk.len().min(remaining)]);
            }
            let body = String::from_utf8_lossy(&buf).to_string();
            Ok(ToolResult {
                ok: true,
                result: json!({ "status": status, "body": body, "truncated": buf.len() >= max_bytes }),
            })
        })
    });

    (specs, handlers)
}

fn is_url_allowed(host: &str, url: &str, allowlist: &[String]) -> bool {
    if allowlist.is_empty() {
        return false;
    }
    allowlist.iter().any(|entry| {
        if entry.starts_with("http://") || entry.starts_with("https://") {
            url.starts_with(entry)
        } else if let Some(suffix) = entry.strip_prefix("*.") {
            host == suffix || host.ends_with(&format!(".{suffix}"))
        } else if let Some(suffix) = entry.strip_prefix('.') {
            host.ends_with(&format!(".{suffix}")) || host == suffix
        } else {
            host == entry
        }
    })
}

// ---- tiny expression evaluator (Shunting-yard + RPN) ----
fn eval_expr(expr: &str) -> Result<f64> {
    let tokens = tokenize(expr)?;
    let rpn = to_rpn(&tokens)?;
    eval_rpn(&rpn)
}

#[derive(Debug, Clone)]
enum Tok {
    Num(f64),
    Op(char),
    LParen,
    RParen,
}

fn tokenize(s: &str) -> Result<Vec<Tok>> {
    let mut out = vec![];
    let mut i = 0usize;
    let chars: Vec<char> = s.chars().collect();
    while i < chars.len() {
        let c = chars[i];
        if c.is_whitespace() {
            i += 1;
            continue;
        }
        if c.is_ascii_digit() || c == '.' {
            let mut j = i + 1;
            while j < chars.len() && (chars[j].is_ascii_digit() || chars[j] == '.') {
                j += 1;
            }
            let num: f64 = s[i..j].parse().map_err(|_| anyhow!("bad number"))?;
            out.push(Tok::Num(num));
            i = j;
            continue;
        }
        match c {
            '+' | '-' | '*' | '/' => {
                out.push(Tok::Op(c));
                i += 1;
            }
            '(' => {
                out.push(Tok::LParen);
                i += 1;
            }
            ')' => {
                out.push(Tok::RParen);
                i += 1;
            }
            _ => return Err(anyhow!("unexpected char: {c}")),
        }
    }
    Ok(out)
}

fn prec(op: char) -> i32 {
    match op {
        '+' | '-' => 1,
        '*' | '/' => 2,
        _ => 0,
    }
}

fn to_rpn(tokens: &[Tok]) -> Result<Vec<Tok>> {
    let mut out = vec![];
    let mut st: Vec<Tok> = vec![];
    for t in tokens {
        match t {
            Tok::Num(_) => out.push(t.clone()),
            Tok::Op(op) => {
                while let Some(top) = st.last() {
                    match top {
                        Tok::Op(op2) if prec(*op2) >= prec(*op) => out.push(st.pop().unwrap()),
                        Tok::LParen => break,
                        _ => break,
                    }
                }
                st.push(t.clone());
            }
            Tok::LParen => st.push(Tok::LParen),
            Tok::RParen => {
                while let Some(top) = st.pop() {
                    match top {
                        Tok::LParen => break,
                        _ => out.push(top),
                    }
                }
            }
        }
    }
    while let Some(t) = st.pop() {
        match t {
            Tok::LParen | Tok::RParen => return Err(anyhow!("mismatched parens")),
            _ => out.push(t),
        }
    }
    Ok(out)
}

fn eval_rpn(rpn: &[Tok]) -> Result<f64> {
    let mut st: Vec<f64> = vec![];
    for t in rpn {
        match t {
            Tok::Num(n) => st.push(*n),
            Tok::Op(op) => {
                let b = st.pop().ok_or_else(|| anyhow!("stack underflow"))?;
                let a = st.pop().ok_or_else(|| anyhow!("stack underflow"))?;
                let v = match op {
                    '+' => a + b,
                    '-' => a - b,
                    '*' => a * b,
                    '/' => a / b,
                    _ => return Err(anyhow!("bad op")),
                };
                st.push(v);
            }
            _ => return Err(anyhow!("bad rpn token")),
        }
    }
    if st.len() != 1 {
        return Err(anyhow!("bad expression"));
    }
    Ok(st[0])
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::tools::ToolRuntimePolicy;
    use wiremock::matchers::{method, path};
    use wiremock::{Mock, MockServer, ResponseTemplate};

    #[test]
    fn test_is_url_allowed() {
        let allowlist = vec![
            "example.com".to_string(),
            "*.trusted.com".to_string(),
            "https://secure.site".to_string(),
        ];

        // Exact match
        assert!(is_url_allowed(
            "example.com",
            "http://example.com/foo",
            &allowlist
        ));
        // Subdomain match
        assert!(is_url_allowed(
            "api.trusted.com",
            "http://api.trusted.com/v1",
            &allowlist
        ));
        // Prefix match
        assert!(is_url_allowed(
            "secure.site",
            "https://secure.site/data",
            &allowlist
        ));
        // Wildcard match for root (user usually expects this)
        assert!(is_url_allowed(
            "trusted.com",
            "http://trusted.com",
            &allowlist
        ));

        // Failures
        assert!(!is_url_allowed("evil.com", "http://evil.com", &allowlist));
        assert!(!is_url_allowed(
            "eviltrusted.com",
            "http://eviltrusted.com",
            &allowlist
        )); // Boundary check
        assert!(!is_url_allowed(
            "insecure.site",
            "http://insecure.site",
            &allowlist
        ));
    }

    #[tokio::test]
    async fn test_http_get_policy() {
        // Start a mock server
        let mock_server = MockServer::start().await;
        Mock::given(method("GET"))
            .and(path("/data"))
            .respond_with(ResponseTemplate::new(200).set_body_string("OK"))
            .mount(&mock_server)
            .await;

        let server_url = format!("{}/data", mock_server.uri());

        // Case 1: Disabled globally
        let policy_disabled = ToolRuntimePolicy {
            enable_tool_loop: true,
            allow_exec_tools: false,
            allowed_exec: vec![],
        };
        let (_, handlers) = builtins();
        let http_get = handlers.get("http_get").unwrap();

        let args = json!({ "url": server_url });
        let res = http_get(&policy_disabled, args.clone()).await;
        assert!(res.is_err());
        assert_eq!(res.unwrap_err().to_string(), "http_get disabled by policy");

        // Case 2: Enabled but not allowed
        let policy_enabled_blocked = ToolRuntimePolicy {
            enable_tool_loop: true,
            allow_exec_tools: true,
            allowed_exec: vec!["google.com".to_string()],
        };
        let res = http_get(&policy_enabled_blocked, args.clone()).await;
        assert!(res.is_err());
        assert_eq!(
            res.unwrap_err().to_string(),
            "http_get blocked by allowlist"
        );

        // Case 3: Enabled and allowed
        // We need to allow the specific IP/port of the mock server
        let policy_allowed = ToolRuntimePolicy {
            enable_tool_loop: true,
            allow_exec_tools: true,
            allowed_exec: vec![mock_server.uri()], // starts_with match
        };
        let res = http_get(&policy_allowed, args).await;
        assert!(res.is_ok());
        let val = res.unwrap().result;
        assert_eq!(val["status"], 200);
        assert_eq!(val["body"], "OK");
    }
}
