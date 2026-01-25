use super::{ToolHandler, ToolResult};
use crate::api::chat::{ToolFunction, ToolSpec};
use crate::api::{base_client_builder, user_agent_value};
use anyhow::{anyhow, Result};
use futures_util::StreamExt;
use serde_json::json;
use std::collections::HashMap;
use std::net::IpAddr;
use tokio::net::lookup_host;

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
            Ok(ToolResult::success(json!({ "utc": now })))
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
            match eval_expr(expr) {
                Ok(v) => Ok(ToolResult::success(json!({ "value": v }))),
                Err(e) => Ok(ToolResult::handler_error(
                    &e.to_string(),
                    Some(json!({"expression": expr})),
                )),
            }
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
            let max_bytes = args
                .get("max_bytes")
                .and_then(|v| v.as_u64())
                .unwrap_or(8192)
                .min(8192) as usize;
            let parsed = reqwest::Url::parse(&url).map_err(|_| anyhow!("invalid url"))?;
            if parsed.scheme() != "http" && parsed.scheme() != "https" {
                return Ok(ToolResult::handler_error(
                    &format!("unsupported scheme: {}", parsed.scheme()),
                    Some(json!({"scheme": parsed.scheme(), "url": url})),
                ));
            }
            if !policy.allow_exec_tools {
                return Ok(ToolResult::policy_error(
                    "http_get disabled by policy",
                    Some(json!({"url": url})),
                ));
            }
            if !is_url_allowed(&parsed, &policy.allowed_exec) {
                return Ok(ToolResult::policy_error(
                    "http_get blocked by allowlist",
                    Some(json!({"url": url, "allowlist": policy.allowed_exec.clone()})),
                ));
            }
            let host = parsed
                .host_str()
                .ok_or_else(|| anyhow!("invalid url host"))?
                .to_string();
            let port = parsed
                .port_or_known_default()
                .ok_or_else(|| anyhow!("invalid url port"))?;
            let resolved_ip = resolve_public_ip(&host, port).await?;
            let resolved_addr = std::net::SocketAddr::new(resolved_ip, port);

            let client = base_client_builder()
                .timeout(std::time::Duration::from_secs(30))
                .redirect(reqwest::redirect::Policy::none())
                .resolve(host.as_str(), resolved_addr)
                .build()?;
            let mut req = client.get(parsed);
            if let Ok(ua) = user_agent_value() {
                req = req.header(reqwest::header::USER_AGENT, ua);
            }
            let resp = req.send().await?;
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
            Ok(ToolResult::success(json!({
                "status": status,
                "body": body,
                "truncated": buf.len() >= max_bytes
            })))
        })
    });

    (specs, handlers)
}

fn is_url_allowed(url: &reqwest::Url, allowlist: &[String]) -> bool {
    if allowlist.is_empty() {
        return false;
    }

    // Block private/loopback IPs
    if let Some(host_str) = url.host_str() {
        if let Ok(ip) = host_str.parse::<std::net::IpAddr>() {
            match ip {
                std::net::IpAddr::V4(ipv4) => {
                    if ipv4.is_private() || ipv4.is_loopback() || ipv4.is_link_local() {
                        return false;
                    }
                }
                std::net::IpAddr::V6(ipv6) => {
                    if ipv6.is_loopback() || (ipv6.segments()[0] & 0xfe00) == 0xfc00 {
                        return false;
                    }
                }
            }
        }
    }

    let host = url.host_str().unwrap_or("").to_lowercase();
    let scheme = url.scheme().to_lowercase();
    let port = url.port_or_known_default();
    let path = url.path();

    allowlist.iter().any(|raw| {
        let entry = raw.trim();
        if entry.is_empty() {
            return false;
        }

        if entry.starts_with("http://") || entry.starts_with("https://") {
            let Ok(allowed) = reqwest::Url::parse(entry) else {
                return false;
            };
            let Some(allowed_host) = allowed.host_str() else {
                return false;
            };
            let allowed_host = allowed_host.to_lowercase();
            if allowed.scheme().to_lowercase() != scheme {
                return false;
            }
            if allowed_host != host {
                return false;
            }
            if allowed.port_or_known_default() != port {
                return false;
            }
            let allowed_path = allowed.path();
            if allowed_path != "/" && !path.starts_with(allowed_path) {
                return false;
            }
            return true;
        }

        let (entry_host, entry_port) = parse_host_port(entry);
        let entry_host = entry_host.to_lowercase();

        if let Some(suffix) = entry_host.strip_prefix("*.") {
            let suffix = suffix.to_lowercase();
            if host.ends_with(&format!(".{}", suffix)) {
                return entry_port.is_none_or(|p| Some(p) == port);
            }
            return false;
        }
        if let Some(suffix) = entry_host.strip_prefix('.') {
            let suffix = suffix.to_lowercase();
            if host.ends_with(&format!(".{}", suffix)) {
                return entry_port.is_none_or(|p| Some(p) == port);
            }
            return false;
        }

        host == entry_host && entry_port.is_none_or(|p| Some(p) == port)
    })
}

fn parse_host_port(entry: &str) -> (String, Option<u16>) {
    let entry = entry.trim();
    if entry.is_empty() {
        return ("".to_string(), None);
    }
    if entry.starts_with('[') {
        if let Some(end) = entry.find(']') {
            let host = entry[1..end].to_string();
            let rest = &entry[end + 1..];
            if let Some(port_str) = rest.strip_prefix(':') {
                if let Ok(port) = port_str.parse::<u16>() {
                    return (host, Some(port));
                }
            }
            return (host, None);
        }
        return (entry.to_string(), None);
    }
    if entry.contains('/') {
        return (entry.to_string(), None);
    }
    if let Some((host, port_str)) = entry.rsplit_once(':') {
        if host.contains(':') {
            return (entry.to_string(), None);
        }
        if let Ok(port) = port_str.parse::<u16>() {
            return (host.to_string(), Some(port));
        }
    }
    (entry.to_string(), None)
}

fn is_public_ip(ip: &IpAddr) -> bool {
    match ip {
        IpAddr::V4(ipv4) => {
            !(ipv4.is_private()
                || ipv4.is_loopback()
                || ipv4.is_link_local()
                || ipv4.is_broadcast()
                || ipv4.is_unspecified()
                || ipv4.is_multicast())
        }
        IpAddr::V6(ipv6) => {
            !(ipv6.is_loopback()
                || ipv6.is_unspecified()
                || ipv6.is_multicast()
                || ipv6.is_unicast_link_local()
                || (ipv6.segments()[0] & 0xfe00) == 0xfc00)
        }
    }
}

async fn resolve_public_ip(host: &str, port: u16) -> Result<IpAddr> {
    if let Ok(ip) = host.parse::<IpAddr>() {
        if is_public_ip(&ip) {
            return Ok(ip);
        }
        return Err(anyhow!("http_get blocked by private ip"));
    }

    let addrs = lookup_host((host, port)).await?;
    for addr in addrs {
        let ip = addr.ip();
        if is_public_ip(&ip) {
            return Ok(ip);
        }
    }
    Err(anyhow!("http_get blocked by resolved private ip"))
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
            let num_str = &s[i..j];
            let num: f64 = num_str
                .parse()
                .map_err(|_| anyhow!("invalid number: '{}'", num_str))?;
            out.push(Tok::Num(num));
            i = j;
            continue;
        }
        match c {
            '+' | '*' | '/' => {
                out.push(Tok::Op(c));
                i += 1;
            }
            '-' => {
                // Handle unary minus: if it's at the start or after an operator or opening paren, treat as unary
                let is_unary =
                    i == 0 || (i > 0 && matches!(chars[i - 1], '(' | '+' | '-' | '*' | '/'));
                if is_unary {
                    // Insert a zero before the minus to handle unary minus as (0 - x)
                    out.push(Tok::Num(0.0));
                    out.push(Tok::Op('-'));
                } else {
                    out.push(Tok::Op(c));
                }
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
            _ => return Err(anyhow!("unexpected character: '{c}' at position {}", i)),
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
                    '/' => {
                        if b == 0.0 {
                            return Err(anyhow!("division by zero"));
                        }
                        a / b
                    }
                    _ => return Err(anyhow!("unknown operator: {}", op)),
                };
                st.push(v);
            }
            _ => return Err(anyhow!("invalid RPN token")),
        }
    }
    if st.len() != 1 {
        return Err(anyhow!(
            "malformed expression: stack has {} values, expected 1",
            st.len()
        ));
    }
    Ok(st[0])
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::tools::ToolRuntimePolicy;

    #[test]
    fn test_is_url_allowed() {
        let allowlist = vec![
            "example.com".to_string(),
            "example.com:8080".to_string(),
            "*.trusted.com".to_string(),
            "*.trusted.com:8443".to_string(),
            "https://secure.site".to_string(),
        ];

        // Helper to parse
        let check = |u: &str| {
            let p = reqwest::Url::parse(u).unwrap();
            is_url_allowed(&p, &allowlist)
        };

        // Exact match
        assert!(check("http://example.com/foo"));
        assert!(check("http://example.com:8080/foo"));
        assert!(check("http://example.com:9090/foo")); // allowed by host-only entry
                                                       // Userinfo should not bypass (host match is distinct)
        assert!(check("http://user:pass@example.com/foo"));

        // Subdomain match
        assert!(check("http://api.trusted.com/v1"));
        assert!(check("https://api.trusted.com:8443/v1"));
        assert!(check("https://api.trusted.com:443/v1")); // allowed by wildcard entry

        // Prefix match
        assert!(check("https://secure.site/data"));

        // Failures
        assert!(!check("http://evil.com"));
        assert!(!check("http://eviltrusted.com")); // Boundary check
        assert!(!check("http://insecure.site"));

        // Private IP blocking
        fn check_ip(ip: &str, allow: bool) {
            let url = format!("http://{}", ip);
            let p = reqwest::Url::parse(&url).unwrap();
            // Even if we explicitly allow it in list, current logic blocks private IPs generally.
            // If we wanted to allow them via explicit list, we'd need to check list BEFORE private check.
            // Updated logic: Blocks private IPs unconditionally for safety per plan.
            let list = vec![ip.to_string()];
            assert_eq!(is_url_allowed(&p, &list), allow);
        }

        check_ip("127.0.0.1", false);
        check_ip("10.0.0.5", false);
        check_ip("192.168.1.1", false);
        check_ip("172.16.0.1", false); // 172.16.x.x is private
        check_ip("8.8.8.8", true); // Public IP
    }

    #[tokio::test]
    async fn test_http_get_policy() {
        let server_url = "http://127.0.0.1/blocked";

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
        assert!(res.is_ok()); // The function should return Ok(ToolResult), not Err
        let tool_result = res.unwrap();
        assert!(!tool_result.ok); // But the ToolResult itself should indicate failure
        assert_eq!(
            tool_result.result,
            json!({ "error": "http_get disabled by policy" })
        );
        assert_eq!(tool_result.error_type, Some("policy".to_string()));

        // Case 2: Enabled but not allowed
        let policy_enabled_blocked = ToolRuntimePolicy {
            enable_tool_loop: true,
            allow_exec_tools: true,
            allowed_exec: vec!["google.com".to_string()],
        };
        let res = http_get(&policy_enabled_blocked, args.clone()).await;
        assert!(res.is_ok()); // The function should return Ok(ToolResult), not Err
        let tool_result = res.unwrap();
        assert!(!tool_result.ok); // But the ToolResult itself should indicate failure
        assert_eq!(
            tool_result.result,
            json!({ "error": "http_get blocked by allowlist" })
        );
        assert_eq!(tool_result.error_type, Some("policy".to_string()));

        // Case 3: Enabled and allowed
        // We need to allow the specific IP/port of the mock server
        // Mock server uses 127.0.0.1 usually. Our strict logic BLOCKS 127.0.0.1.
        // So this test case needs to expect failure OR we need to relax the logic for the test context?
        // Or we use a public IP in the test (cant rely on network).
        // Let's modify the test to verify it IS blocked because it is local, OR
        // allow local IPs if explicitly listed?
        // The prompt asked to block private IPs "even when allowlisted".
        // So this test case SHOULD fail unless we change the requirement.

        let policy_allowed = ToolRuntimePolicy {
            enable_tool_loop: true,
            allow_exec_tools: true,
            allowed_exec: vec!["127.0.0.1".to_string()],
        };
        let res = http_get(&policy_allowed, args).await;
        assert!(res.is_ok()); // The function should return Ok(ToolResult), not Err
        let tool_result = res.unwrap();
        assert!(!tool_result.ok); // But the ToolResult itself should indicate failure
        assert_eq!(
            tool_result.result,
            json!({ "error": "http_get blocked by allowlist" })
        );
        assert_eq!(tool_result.error_type, Some("policy".to_string()));
    }

    #[test]
    fn test_is_url_allowed_host_port_format() {
        let allowlist = vec![
            "example.com:8080".to_string(),
            "api.test.com:3000".to_string(),
            "localhost:9000".to_string(),
        ];

        // Helper to parse
        let check = |u: &str| {
            let p = reqwest::Url::parse(u).unwrap();
            is_url_allowed(&p, &allowlist)
        };

        // Host:port matches
        assert!(check("http://example.com:8080/path"));
        assert!(check("https://api.test.com:3000/api"));
        assert!(check("http://localhost:9000/admin"));

        // Mismatched ports should fail
        assert!(!check("http://example.com:9000/path")); // Wrong port
        assert!(!check("http://api.test.com:4000/api")); // Wrong port
        assert!(!check("https://localhost:8080/admin")); // Wrong port

        // Mismatched hosts should fail
        assert!(!check("http://other.com:8080/path")); // Wrong host
        assert!(!check("https://different.com:3000/api")); // Wrong host

        // Default ports should not match explicit port requirements
        assert!(!check("http://example.com")); // Missing port (would use default 80)
    }

    #[test]
    fn test_calc_unary_minus() {
        assert_eq!(eval_expr("-5").unwrap(), -5.0);
        assert_eq!(eval_expr("10 + (-5)").unwrap(), 5.0);
        assert_eq!(eval_expr("(-3) * 2").unwrap(), -6.0);
        assert_eq!(eval_expr("10 - (-5)").unwrap(), 15.0);
    }

    #[test]
    fn test_calc_division_by_zero() {
        let result = eval_expr("10 / 0");
        assert!(result.is_err());
        assert!(result.unwrap_err().to_string().contains("division by zero"));
    }
}
