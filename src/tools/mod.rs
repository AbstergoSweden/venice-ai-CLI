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
        reg.merge_specs(specs);
        Ok(reg)
    }

    pub fn merge_specs(&mut self, new_specs: Vec<ToolSpec>) {
        let mut seen = std::collections::HashSet::new();
        // We want new specs to override old ones.
        // Strategy: Filter out any existing specs that have names present in new_specs, then extend.
        for s in &new_specs {
            seen.insert(s.function.name.clone());
        }
        self.specs.retain(|s| !seen.contains(&s.function.name));
        self.specs.extend(new_specs);
    }

    pub fn specs(&self) -> Vec<ToolSpec> {
        self.specs.clone()
    }

    pub fn has_handler(&self, name: &str) -> bool {
        self.handlers.contains_key(name)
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

#[cfg(test)]
mod tests {
    use super::*;
    use crate::api::chat::ToolFunction;

    #[test]
    fn test_deduplication() {
        let mut reg = ToolRegistry::builtins();
        let initial_count = reg.specs.len();

        // Create a duplicate spec for "calc"
        let override_spec = ToolSpec {
            tool_type: "function".to_string(),
            function: ToolFunction {
                name: "calc".to_string(),
                description: Some("Overridden description".to_string()),
                parameters: json!({}),
            },
        };

        // Create a new tool spec
        let new_spec = ToolSpec {
            tool_type: "function".to_string(),
            function: ToolFunction {
                name: "new_tool".to_string(),
                description: None,
                parameters: json!({}),
            },
        };

        reg.merge_specs(vec![override_spec.clone(), new_spec]);

        // "calc" should not be duplicated, just replaced. "new_tool" should be added.
        assert_eq!(reg.specs.len(), initial_count + 1);

        let calc = reg
            .specs
            .iter()
            .find(|s| s.function.name == "calc")
            .unwrap();
        assert_eq!(
            calc.function.description.as_deref(),
            Some("Overridden description")
        );

        // Handler should still exist for calc (we didn't touch handlers)
        assert!(reg.handlers.contains_key("calc"));
    }
}
