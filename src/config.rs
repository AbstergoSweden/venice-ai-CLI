use anyhow::{Context, Result};
use directories::ProjectDirs;
use serde::{Deserialize, Serialize};
use std::fs;
use std::path::PathBuf;

#[derive(Debug, Clone)]
pub struct ConfigPaths {
    pub config_file: PathBuf,
    pub data_dir: PathBuf,
}

impl ConfigPaths {
    pub fn discover() -> Result<Self> {
        let config_override = std::env::var("VENICE_CONFIG_DIR").ok().map(PathBuf::from);
        let data_override = std::env::var("VENICE_DATA_DIR").ok().map(PathBuf::from);
        
        // Only skip ProjectDirs lookup if BOTH overrides are set
        let proj = if config_override.is_some() && data_override.is_some() {
            None
        } else {
            Some(
                ProjectDirs::from("ai", "venice", "venice-cli")
                    .context("failed to resolve config directories")?,
            )
        };

        let config_dir = match config_override {
            Some(dir) => dir,
            None => proj
                .as_ref()
                .context("VENICE_CONFIG_DIR not set and failed to resolve system config dir")?
                .config_dir()
                .to_path_buf(),
        };
        
        let data_dir = match data_override {
            Some(dir) => dir,
            None => proj
                .as_ref()
                .context("VENICE_DATA_DIR not set and failed to resolve system data dir")?
                .data_local_dir()
                .to_path_buf(),
        };

        fs::create_dir_all(&config_dir)?;
        fs::create_dir_all(&data_dir)?;
        Ok(Self {
            config_file: config_dir.join("config.toml"),
            data_dir,
        })
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct VeniceParameters {
    #[serde(default)]
    pub include_venice_system_prompt: bool,
    #[serde(default)]
    pub character_slug: Option<String>,
    #[serde(default)]
    pub parallel_tool_calls: bool,
    #[serde(default)]
    pub prompt_cache_key: Option<String>,
}

impl Default for VeniceParameters {
    fn default() -> Self {
        Self {
            include_venice_system_prompt: true,
            character_slug: None,
            parallel_tool_calls: true,
            prompt_cache_key: None,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ToolPolicy {
    #[serde(default)]
    pub enable_tool_loop: bool,
    #[serde(default)]
    pub allow_exec_tools: bool,
    #[serde(default)]
    pub allowed_exec: Vec<String>,
}

impl Default for ToolPolicy {
    fn default() -> Self {
        Self {
            enable_tool_loop: true,
            allow_exec_tools: false,
            allowed_exec: vec![],
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct Config {
    #[serde(default = "default_base_url")]
    pub base_url: String,

    #[serde(default)]
    pub api_key: Option<String>,

    #[serde(default = "default_model")]
    pub default_model: String,

    #[serde(default)]
    pub system_prompt: Option<String>,

    #[serde(default)]
    pub venice_parameters: VeniceParameters,

    #[serde(default)]
    pub tool_policy: ToolPolicy,

    /// Auto-refresh models when cache older than this many hours.
    #[serde(default = "default_models_ttl_hours")]
    pub models_ttl_hours: u64,

    /// Auto-refresh characters when cache older than this many hours.
    #[serde(default = "default_characters_ttl_hours")]
    pub characters_ttl_hours: u64,

    /// Maximum number of tool loops allowed in a single chat completion.
    #[serde(default = "default_max_tool_loops")]
    pub max_tool_loops: usize,

    /// Tool execution timeout in seconds.
    #[serde(default = "default_tool_exec_timeout_secs")]
    pub tool_exec_timeout_secs: u64,

    /// Maximum tool result size in bytes.
    #[serde(default = "default_tool_result_max_bytes")]
    pub tool_result_max_bytes: u64,
}

fn default_base_url() -> String {
    "https://api.venice.ai/api/v1".to_string()
}
fn default_model() -> String {
    "venice-uncensored".to_string()
}
fn default_models_ttl_hours() -> u64 {
    24
}
fn default_characters_ttl_hours() -> u64 {
    24
}
pub fn default_max_tool_loops() -> usize {
    12
}
pub fn default_tool_exec_timeout_secs() -> u64 {
    30
}
pub fn default_tool_result_max_bytes() -> u64 {
    32 * 1024
}

impl Config {
    pub fn load_or_create(paths: &ConfigPaths) -> Result<Self> {
        if paths.config_file.exists() {
            let s = fs::read_to_string(&paths.config_file)?;
            let cfg: Config = toml::from_str(&s)?;
            Ok(cfg)
        } else {
            let cfg = Config {
                base_url: default_base_url(),
                api_key: None,
                default_model: default_model(),
                system_prompt: None,
                venice_parameters: VeniceParameters::default(),
                tool_policy: ToolPolicy::default(),
                models_ttl_hours: default_models_ttl_hours(),
                characters_ttl_hours: default_characters_ttl_hours(),
                max_tool_loops: default_max_tool_loops(),
                tool_exec_timeout_secs: default_tool_exec_timeout_secs(),
                tool_result_max_bytes: default_tool_result_max_bytes(),
            };
            cfg.save(paths)?;
            Ok(cfg)
        }
    }

    pub fn save(&self, paths: &ConfigPaths) -> Result<()> {
        let s = toml::to_string_pretty(self)?;
        fs::write(&paths.config_file, s)?;
        Ok(())
    }

    pub fn redacted_pretty_toml(&self) -> Result<String> {
        let mut c = self.clone();
        if c.api_key.is_some() {
            c.api_key = Some("REDACTED".to_string());
        }
        Ok(toml::to_string_pretty(&c)?)
    }
}
