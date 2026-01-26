use crate::api::VeniceClient;
use crate::cache::Cache;
use crate::config::Config;
use crate::settings::Settings;
use crate::tools::{ToolRegistry, ToolResult, ToolRuntimePolicy};
use anyhow::{anyhow, Result};
use futures_util::StreamExt;
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use std::time::Duration;
use std::time::Instant;
use tokio::time::timeout;
use uuid::Uuid;

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Role {
    System,
    Developer,
    User,
    Assistant,
    Tool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Message {
    pub role: Role,

    #[serde(skip_serializing_if = "Option::is_none")]
    pub content: Option<Value>,

    #[serde(skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,

    #[serde(skip_serializing_if = "Option::is_none")]
    pub tool_call_id: Option<String>,

    #[serde(skip_serializing_if = "Option::is_none")]
    pub tool_calls: Option<Vec<ToolCall>>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ToolFunction {
    pub name: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,
    pub parameters: Value,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ToolSpec {
    #[serde(rename = "type")]
    pub tool_type: String,
    pub function: ToolFunction,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ChatRequest {
    pub model: String,
    pub messages: Vec<Message>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub tools: Option<Vec<ToolSpec>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub tool_choice: Option<Value>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub stream: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub stream_options: Option<StreamOptions>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub venice_parameters: Option<Value>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct StreamOptions {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub include_usage: Option<bool>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct ChatResponse {
    pub choices: Vec<Choice>,
    #[serde(default)]
    pub usage: Option<Usage>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct Choice {
    pub message: AssistantMessage,
    #[allow(dead_code)]
    pub finish_reason: Option<String>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct AssistantMessage {
    #[allow(dead_code)]
    pub role: String,
    pub content: Option<String>,
    #[serde(default)]
    pub tool_calls: Vec<ToolCall>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Usage {
    pub completion_tokens: i64,
    pub prompt_tokens: i64,
    pub total_tokens: i64,
    #[serde(default)]
    pub prompt_tokens_details: Option<PromptTokensDetails>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PromptTokensDetails {
    pub cached_tokens: Option<i64>,
    pub cache_creation_input_tokens: Option<i64>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ToolCall {
    pub id: String,
    #[serde(rename = "type")]
    pub tool_type: String,
    pub function: ToolCallFunction,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ToolCallFunction {
    pub name: String,
    pub arguments: String,
}

/// Creates (or continues) a local conversation and runs a chat completion, optionally looping through tool calls.
#[allow(clippy::too_many_arguments)]
pub async fn chat_one_shot<F>(
    client: &VeniceClient,
    cache: Option<&mut Cache>,
    cfg: &Config,
    settings: &Settings,
    tools: &ToolRegistry,
    policy: &ToolRuntimePolicy,
    model: &str,
    convo_title: &str,
    user_message: &str,
    stream: bool,
    convo_id: Option<&str>,
    mut on_token: Option<F>,
) -> Result<()>
where
    F: FnMut(String) + Send,
{
    let convo = if let Some(id) = convo_id {
        Uuid::parse_str(id).map_err(|e| anyhow!("invalid convo id: {e}"))?
    } else {
        Uuid::new_v4()
    };

    if let Some(c) = cache.as_ref() {
        c.ensure_schema()?;
        if convo_id.is_some() && c.convo_get(convo)?.is_none() {
            eprintln!("conversation not found; creating new conversation with provided id");
        }
        let params = build_venice_parameters(cfg);
        c.convo_upsert_meta(
            convo,
            convo_title,
            Some(model.to_string()),
            Some(params.to_string()),
            cfg.venice_parameters.character_slug.clone(),
        )?;
    }

    let mut messages: Vec<Message> = vec![];
    if let Some(sp) = cfg.system_prompt.as_ref() {
        messages.push(Message {
            role: Role::System,
            content: Some(json!(sp)),
            name: None,
            tool_call_id: None,
            tool_calls: None,
        });
    }

    // Append cached history if continuing
    if let (Some(c), Some(_)) = (cache.as_ref(), convo_id) {
        let hist = c.convo_messages(convo)?;
        messages.extend(hist);
    } else {
        // New conversation record
        if let Some(c) = cache.as_ref() {
            c.convo_create(convo, "session")?;
        }
    }

    messages.push(Message {
        role: Role::User,
        content: Some(json!(user_message)),
        name: None,
        tool_call_id: None,
        tool_calls: None,
    });

    if let Some(c) = cache.as_ref() {
        c.message_put(convo, &messages[messages.len() - 1])?;
    }

    let mut loop_guard = 0usize;
    let max_loops = if settings.model.skip_loop_detection {
        usize::MAX
    } else {
        cfg.max_tool_loops.max(1)
    };

    loop {
        loop_guard += 1;
        if loop_guard > max_loops {
            return Err(anyhow!("tool loop exceeded {max_loops} turns; aborting"));
        }

        let req = build_request(cfg, settings, tools, policy, model, &messages, stream)?;
        if stream {
            let started = Instant::now();
            // streaming: capture assistant output and tool calls.
            let streamed = match stream_chat(client, req, on_token.as_mut()).await {
                Ok(s) => s,
                Err(err) => {
                    if let Some(c) = cache.as_ref() {
                        let _ = c.stats_record(model, None, started.elapsed().as_millis(), false);
                    }
                    return Err(err);
                }
            };
            let tool_calls = if streamed.tool_calls.is_empty() {
                None
            } else {
                Some(streamed.tool_calls)
            };
            let m = Message {
                role: Role::Assistant,
                content: if streamed.content.is_empty() {
                    None
                } else {
                    Some(json!(streamed.content))
                },
                name: None,
                tool_call_id: None,
                tool_calls,
            };
            messages.push(m.clone());
            if let Some(c) = cache.as_ref() {
                c.message_put(convo, &m)?;
                if settings.model.track_usage {
                    let _ = c.stats_record(
                        model,
                        streamed.usage.as_ref(),
                        started.elapsed().as_millis(),
                        true,
                    );
                } else {
                    let _ = c.stats_record(model, None, started.elapsed().as_millis(), true);
                }
            }

            let Some(tool_calls) = m.tool_calls.clone() else {
                break;
            };
            if !policy.enable_tool_loop {
                break;
            }

            for tc in &tool_calls {
                let res = run_tool_call(cfg, tools, policy, tc).await;
                let tool_msg = Message {
                    role: Role::Tool,
                    content: Some(res),
                    name: Some(tc.function.name.clone()),
                    tool_call_id: Some(tc.id.clone()),
                    tool_calls: None,
                };
                messages.push(tool_msg.clone());
                if let Some(c) = cache.as_ref() {
                    c.message_put(convo, &tool_msg)?;
                }
            }
            continue;
        }

        let url = client.url("/chat/completions");
        let started = Instant::now();
        let resp = match client
            .execute_with_retry(client.client.post(url).json(&req))
            .await
        {
            Ok(resp) => resp,
            Err(err) => {
                if let Some(c) = cache.as_ref() {
                    let _ = c.stats_record(model, None, started.elapsed().as_millis(), false);
                }
                return Err(err);
            }
        };
        let resp = match resp.error_for_status() {
            Ok(resp) => resp,
            Err(err) => {
                if let Some(c) = cache.as_ref() {
                    let _ = c.stats_record(model, None, started.elapsed().as_millis(), false);
                }
                return Err(err.into());
            }
        };
        let json: ChatResponse = match resp.json().await {
            Ok(v) => v,
            Err(err) => {
                if let Some(c) = cache.as_ref() {
                    let _ = c.stats_record(model, None, started.elapsed().as_millis(), false);
                }
                return Err(err.into());
            }
        };
        let choice = json
            .choices
            .first()
            .ok_or_else(|| anyhow!("missing choices"))?;
        let tool_calls = if choice.message.tool_calls.is_empty() {
            None
        } else {
            Some(choice.message.tool_calls.clone())
        };
        if let Some(content) = choice.message.content.as_ref() {
            println!("{content}");
        }
        let m = Message {
            role: Role::Assistant,
            content: choice.message.content.as_ref().map(|c| json!(c)),
            name: None,
            tool_call_id: None,
            tool_calls,
        };
        messages.push(m.clone());
        if let Some(c) = cache.as_ref() {
            c.message_put(convo, &m)?;
            if settings.model.track_usage {
                let _ = c.stats_record(
                    model,
                    json.usage.as_ref(),
                    started.elapsed().as_millis(),
                    true,
                );
            } else {
                let _ = c.stats_record(model, None, started.elapsed().as_millis(), true);
            }
        }

        if !policy.enable_tool_loop || choice.message.tool_calls.is_empty() {
            break;
        }

        // Execute tool calls
        for tc in &choice.message.tool_calls {
            let res = run_tool_call(cfg, tools, policy, tc).await;
            let tool_msg = Message {
                role: Role::Tool,
                content: Some(res),
                name: Some(tc.function.name.clone()),
                tool_call_id: Some(tc.id.clone()),
                tool_calls: None,
            };
            messages.push(tool_msg.clone());
            if let Some(c) = cache.as_ref() {
                c.message_put(convo, &tool_msg)?;
            }
        }
    }

    Ok(())
}

async fn stream_chat<F>(
    client: &VeniceClient,
    req: ChatRequest,
    mut on_token: Option<&mut F>,
) -> Result<StreamResult>
where
    F: FnMut(String) + Send,
{
    let url = client.url("/chat/completions");
    let resp = client
        .execute_with_retry(client.client.post(url).json(&req))
        .await?
        .error_for_status()?;

    let mut stream = resp.bytes_stream();
    let mut buf: Vec<u8> = Vec::new();
    let mut state = StreamState::default();
    let mut done = false;

    while let Some(item) = stream.next().await {
        let b = item?;
        buf.extend_from_slice(&b);
        for event in drain_sse_events(&mut buf) {
            let data = parse_sse_data(&event);
            if data.is_empty() {
                continue;
            }
            if data.trim() == "[DONE]" {
                done = true;
                break;
            }
            if let Ok(v) = serde_json::from_str::<Value>(&data) {
                ingest_stream_value(&mut state, &v, &mut on_token);
            }
        }
        if done {
            break;
        }
    }

    println!();
    let tool_calls = finalize_tool_calls(state.tool_calls);
    Ok(StreamResult {
        content: state.content,
        tool_calls,
        usage: state.usage,
    })
}

fn ingest_stream_value<F>(state: &mut StreamState, v: &Value, on_token: &mut Option<&mut F>)
where
    F: FnMut(String) + Send,
{
    if let Some(content) = v
        .pointer("/choices/0/delta/content")
        .and_then(|x| x.as_str())
    {
        state.content.push_str(content);
        print!("{content}");
        if let Some(cb) = on_token {
            cb(content.to_string());
        }
    } else if let Some(content) = v
        .pointer("/choices/0/message/content")
        .and_then(|x| x.as_str())
    {
        state.content.push_str(content);
        print!("{content}");
        if let Some(cb) = on_token {
            cb(content.to_string());
        }
    }

    if let Some(tool_calls) = v
        .pointer("/choices/0/delta/tool_calls")
        .and_then(|x| x.as_array())
    {
        for tc in tool_calls {
            let index = tc.get("index").and_then(|x| x.as_u64()).unwrap_or(0) as usize;
            while state.tool_calls.len() <= index {
                state.tool_calls.push(StreamToolCall::default());
            }
            let entry = &mut state.tool_calls[index];
            if let Some(id) = tc.get("id").and_then(|x| x.as_str()) {
                entry.id = Some(id.to_string());
            }
            if let Some(tool_type) = tc.get("type").and_then(|x| x.as_str()) {
                entry.tool_type = Some(tool_type.to_string());
            }
            if let Some(function) = tc.get("function") {
                if let Some(name) = function.get("name").and_then(|x| x.as_str()) {
                    entry.name = Some(name.to_string());
                }
                if let Some(arguments) = function.get("arguments").and_then(|x| x.as_str()) {
                    entry.arguments.push_str(arguments);
                }
            }
        }
    } else if let Some(tool_calls) = v
        .pointer("/choices/0/message/tool_calls")
        .and_then(|x| x.as_array())
    {
        // Non-delta path, mirror the full message if provided.
        state.tool_calls.clear();
        for tc in tool_calls {
            let entry = StreamToolCall {
                id: tc.get("id").and_then(|x| x.as_str()).map(|s| s.to_string()),
                tool_type: tc
                    .get("type")
                    .and_then(|x| x.as_str())
                    .map(|s| s.to_string()),
                name: tc
                    .get("function")
                    .and_then(|f| f.get("name"))
                    .and_then(|x| x.as_str())
                    .map(|s| s.to_string()),
                arguments: tc
                    .get("function")
                    .and_then(|f| f.get("arguments"))
                    .and_then(|x| x.as_str())
                    .map(|s| s.to_string())
                    .unwrap_or_default(),
            };
            state.tool_calls.push(entry);
        }
    }

    if let Some(usage_val) = v.get("usage") {
        if let Ok(usage) = serde_json::from_value::<Usage>(usage_val.clone()) {
            state.usage = Some(usage);
        }
    } else if let Some(usage_val) = v.pointer("/choices/0/usage") {
        if let Ok(usage) = serde_json::from_value::<Usage>(usage_val.clone()) {
            state.usage = Some(usage);
        }
    }
}

fn build_request(
    cfg: &Config,
    settings: &Settings,
    tools: &ToolRegistry,
    policy: &ToolRuntimePolicy,
    model: &str,
    messages: &[Message],
    stream: bool,
) -> Result<ChatRequest> {
    let tools_vec = tools.specs();
    let venice_parameters = build_venice_parameters(cfg);
    let stream_options = if stream && settings.model.track_usage {
        Some(StreamOptions {
            include_usage: Some(true),
        })
    } else {
        None
    };

    Ok(ChatRequest {
        model: model.to_string(),
        messages: messages.to_vec(),
        tools: if policy.enable_tool_loop {
            Some(tools_vec)
        } else {
            None
        },
        tool_choice: None,
        stream: Some(stream),
        stream_options,
        venice_parameters: Some(venice_parameters),
    })
}

fn build_venice_parameters(cfg: &Config) -> Value {
    json!({
        "include_venice_system_prompt": cfg.venice_parameters.include_venice_system_prompt,
        "parallel_tool_calls": cfg.venice_parameters.parallel_tool_calls,
        "character_slug": cfg.venice_parameters.character_slug,
        "prompt_cache_key": cfg.venice_parameters.prompt_cache_key,
    })
}

async fn run_tool_call(
    cfg: &Config,
    tools: &ToolRegistry,
    policy: &ToolRuntimePolicy,
    tc: &ToolCall,
) -> Value {
    let args: Value = serde_json::from_str(&tc.function.arguments)
        .unwrap_or_else(|_| json!({ "raw": tc.function.arguments }));

    let timeout_secs = cfg.tool_exec_timeout_secs.max(1);
    let exec_timeout = Duration::from_secs(timeout_secs);
    let res = match timeout(exec_timeout, tools.execute(policy, &tc.function.name, args)).await {
        Ok(Ok(r)) => r,
        Ok(Err(e)) => ToolResult::handler_error(
            &e.to_string(),
            Some(json!({ "tool_name": &tc.function.name })),
        ),
        Err(_) => ToolResult::handler_error(
            "tool execution timed out",
            Some(json!({
                "tool_name": &tc.function.name,
                "timeout_seconds": timeout_secs
            })),
        ),
    };

    let max_bytes = cfg.tool_result_max_bytes.max(1) as usize;
    cap_tool_result(res.into_value(), max_bytes)
}

fn cap_tool_result(value: Value, max_bytes: usize) -> Value {
    let Ok(bytes) = serde_json::to_vec(&value) else {
        return json!({
            "ok": false,
            "result": { "error": "tool result serialization failed" }
        });
    };
    if bytes.len() <= max_bytes {
        return value;
    }
    json!({
        "ok": false,
        "result": {
            "error": "tool result too large",
            "max_bytes": max_bytes,
            "actual_bytes": bytes.len()
        }
    })
}

#[derive(Debug, Default)]
struct StreamToolCall {
    id: Option<String>,
    tool_type: Option<String>,
    name: Option<String>,
    arguments: String,
}

#[derive(Debug, Default)]
struct StreamState {
    content: String,
    tool_calls: Vec<StreamToolCall>,
    usage: Option<Usage>,
}

struct StreamResult {
    content: String,
    tool_calls: Vec<ToolCall>,
    usage: Option<Usage>,
}

fn drain_sse_events(buf: &mut Vec<u8>) -> Vec<Vec<u8>> {
    let mut out = Vec::new();
    loop {
        let Some((pos, sep_len)) = find_sse_boundary(buf) else {
            break;
        };
        let event = buf[..pos].to_vec();
        buf.drain(..pos + sep_len);
        out.push(event);
    }
    out
}

fn find_sse_boundary(buf: &[u8]) -> Option<(usize, usize)> {
    let mut i = 0usize;
    while i + 1 < buf.len() {
        if buf[i] == b'\n' && buf[i + 1] == b'\n' {
            return Some((i, 2));
        }
        if i + 3 < buf.len()
            && buf[i] == b'\r'
            && buf[i + 1] == b'\n'
            && buf[i + 2] == b'\r'
            && buf[i + 3] == b'\n'
        {
            return Some((i, 4));
        }
        i += 1;
    }
    None
}

fn parse_sse_data(event: &[u8]) -> String {
    let s = String::from_utf8_lossy(event);
    let mut data_lines = Vec::new();
    for line in s.lines() {
        if let Some(rest) = line.strip_prefix("data:") {
            data_lines.push(rest.trim_start().to_string());
        }
    }
    data_lines.join("\n")
}

fn finalize_tool_calls(stream_calls: Vec<StreamToolCall>) -> Vec<ToolCall> {
    let mut out = Vec::new();
    for tc in stream_calls.into_iter() {
        let Some(id) = tc.id else {
            continue;
        };
        let Some(name) = tc.name else {
            continue;
        };
        let tool_type = tc.tool_type.unwrap_or_else(|| "function".to_string());
        let arguments = if tc.arguments.is_empty() {
            "{}".to_string()
        } else {
            tc.arguments
        };
        out.push(ToolCall {
            id,
            tool_type,
            function: ToolCallFunction { name, arguments },
        });
    }
    out
}
