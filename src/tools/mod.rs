mod builtin;

use anyhow::{anyhow, Result};
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use std::collections::HashMap;
use std::path::Path;

use crate::api::chat::ToolSpec;

#[derive(Debug, Clone)]
pub struct ToolRuntimePolicy {
    pub enable_tool_loop: bool,
    pub allow_exec_tools: bool,
    pub allowed_exec: Vec<String>,
}

impl ToolRuntimePolicy {
    pub fn from_config(cfg: &crate::config::Config) -> Self {
        Self {
            enable_tool_loop: cfg.tool_policy.enable_tool_loop,
            allow_exec_tools: cfg.tool_policy.allow_exec_tools,
            allowed_exec: cfg.tool_policy.allowed_exec.clone(),
        }
    }
}

#[derive(Debug, Clone)]
pub struct ToolRegistry {
    specs: Vec<ToolSpec>,
    handlers: HashMap<String, ToolHandler>,
}

type ToolHandler = for<'a> fn(&'a ToolRuntimePolicy, Value) -> ToolHandlerFuture<'a>;
type ToolHandlerFuture<'a> =
    std::pin::Pin<Box<dyn std::future::Future<Output = Result<ToolResult>> + Send + 'a>>;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ToolResult {
    pub ok: bool,
    pub result: Value,
}

impl ToolResult {
    pub fn into_value(self) -> Value {
        json!({
            "ok": self.ok,
            "result": self.result
        })
    }
}

impl ToolRegistry {
    pub fn builtins() -> Self {
        let mut reg = Self {
            specs: vec![],
            handlers: HashMap::new(),
        };

        let (specs, handlers) = builtin::builtins();
        reg.specs = specs;
        reg.handlers = handlers;
        reg
    }

    pub fn from_file(p: &Path) -> Result<Self> {
        let s = std::fs::read_to_string(p)?;
        let specs: Vec<ToolSpec> =
            serde_json::from_str(&s).map_err(|e| anyhow!("invalid tools json: {e}"))?;
        // No handlers provided; file tools are "declare-only" unless they match built-ins.
        let mut reg = Self::builtins();
        reg.specs.extend(specs);
        Ok(reg)
    }

    pub fn specs(&self) -> Vec<ToolSpec> {
        self.specs.clone()
    }

    pub async fn execute(
        &self,
        policy: &ToolRuntimePolicy,
        name: &str,
        args: Value,
    ) -> Result<ToolResult> {
        if let Some(h) = self.handlers.get(name) {
            h(policy, args).await
        } else {
            Err(anyhow!("no tool handler registered for: {name}"))
        }
    }
}
