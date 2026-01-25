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
    #[serde(skip_serializing_if = "Option::is_none")]
    pub error_type: Option<String>, // "policy" or "handler"
    #[serde(skip_serializing_if = "Option::is_none")]
    pub error_context: Option<Value>, // Additional context about the error
}

impl ToolResult {
    pub fn success(result: Value) -> Self {
        Self {
            ok: true,
            result,
            error_type: None,
            error_context: None,
        }
    }

    pub fn policy_error(message: &str, context: Option<Value>) -> Self {
        Self {
            ok: false,
            result: json!({ "error": message }),
            error_type: Some("policy".to_string()),
            error_context: context,
        }
    }

    pub fn handler_error(message: &str, context: Option<Value>) -> Self {
        Self {
            ok: false,
            result: json!({ "error": message }),
            error_type: Some("handler".to_string()),
            error_context: context,
        }
    }

    pub fn into_value(self) -> Value {
        json!({
            "ok": self.ok,
            "result": self.result,
            "error_type": self.error_type,
            "error_context": self.error_context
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
        let value: Value =
            serde_json::from_str(&s).map_err(|e| anyhow!("invalid tools json: {e}"))?;
        let specs: Vec<ToolSpec> = if value.is_array() {
            serde_json::from_value(value).map_err(|e| anyhow!("invalid tools array: {e}"))?
        } else if let Some(tools) = value.get("tools") {
            serde_json::from_value(tools.clone())
                .map_err(|e| anyhow!("invalid tools object: {e}"))?
        } else {
            return Err(anyhow!(
                "invalid tools json: expected array or object with \"tools\""
            ));
        };
        let specs = dedupe_specs(specs);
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
            Ok(ToolResult::handler_error(
                &format!("no tool handler registered for: {name}"),
                Some(json!({"tool_name": name})),
            ))
        }
    }
}

fn dedupe_specs(specs: Vec<ToolSpec>) -> Vec<ToolSpec> {
    let mut out: Vec<ToolSpec> = Vec::new();
    let mut index: HashMap<String, usize> = HashMap::new();
    for spec in specs {
        let name = spec.function.name.clone();
        if let Some(idx) = index.get(&name).copied() {
            out[idx] = spec;
        } else {
            index.insert(name, out.len());
            out.push(spec);
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::api::chat::ToolFunction;
    use serde_json::json;
    use std::fs;
    use tempfile::tempdir;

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

    #[test]
    fn tools_file_accepts_array_form() {
        let dir = tempdir().unwrap();
        let path = dir.path().join("tools.json");
        let payload = json!([
            {
                "type": "function",
                "function": {
                    "name": "array_tool",
                    "description": "from array",
                    "parameters": {}
                }
            }
        ]);
        fs::write(&path, serde_json::to_string_pretty(&payload).unwrap()).unwrap();

        let reg = ToolRegistry::from_file(&path).unwrap();
        let spec = reg
            .specs()
            .into_iter()
            .find(|s| s.function.name == "array_tool")
            .expect("array_tool missing");
        assert_eq!(spec.function.description.as_deref(), Some("from array"));
    }

    #[test]
    fn tools_file_accepts_object_with_tools_and_dedupes() {
        let dir = tempdir().unwrap();
        let path = dir.path().join("tools.json");
        let payload = json!({
            "tools": [
                {
                    "type": "function",
                    "function": {
                        "name": "calc",
                        "description": "override one",
                        "parameters": {}
                    }
                },
                {
                    "type": "function",
                    "function": {
                        "name": "calc",
                        "description": "override two",
                        "parameters": {}
                    }
                },
                {
                    "type": "function",
                    "function": {
                        "name": "obj_tool",
                        "description": "from object",
                        "parameters": {}
                    }
                }
            ]
        });
        fs::write(&path, serde_json::to_string_pretty(&payload).unwrap()).unwrap();

        let reg = ToolRegistry::from_file(&path).unwrap();
        let calc = reg
            .specs()
            .into_iter()
            .find(|s| s.function.name == "calc")
            .expect("calc missing");
        assert_eq!(calc.function.description.as_deref(), Some("override two"));

        let obj = reg
            .specs()
            .into_iter()
            .find(|s| s.function.name == "obj_tool")
            .expect("obj_tool missing");
        assert_eq!(obj.function.description.as_deref(), Some("from object"));
    }
}
