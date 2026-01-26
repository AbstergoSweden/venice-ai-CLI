use crate::api::VeniceClient;
use crate::cache::Cache;
use crate::config::{
    default_max_tool_loops, default_tool_exec_timeout_secs, default_tool_result_max_bytes, Config,
    ConfigPaths,
};
use crate::history::{self, ExportFormat};
use crate::repl::run_repl;
use crate::settings::Settings;
use crate::stats;
use crate::tools::{ToolRegistry, ToolRuntimePolicy};
use anyhow::{anyhow, Result};
use clap::{Parser, Subcommand};
use std::path::PathBuf;

#[derive(Parser, Debug)]
#[command(
    name = "venice",
    version,
    about = "Venice.ai CLI (Rust): chat, tools, models sync, characters, local cache"
)]
pub struct Args {
    /// Override base URL (default: https://api.venice.ai/api/v1)
    #[arg(long, env = "VENICE_BASE_URL")]
    pub base_url: Option<String>,

    /// API key (defaults to env VENICE_API_KEY; config can also store it, but env is recommended)
    #[arg(long, env = "VENICE_API_KEY")]
    pub api_key: Option<String>,

    /// Optional tools registry JSON file (OpenAI tools/functions schema)
    #[arg(long)]
    pub tools: Option<PathBuf>,

    /// Disable local cache usage (no conversation persistence)
    #[arg(long)]
    pub no_cache: bool,

    /// Enable verbose debug output (sets RUST_LOG=debug)
    #[arg(long, short)]
    pub verbose: bool,

    #[command(subcommand)]
    pub cmd: Command,
}

#[derive(Subcommand, Debug)]
pub enum Command {
    /// One-shot chat completion
    Chat {
        /// Message content (user)
        message: String,

        /// Model id (defaults to config default_model)
        #[arg(long)]
        model: Option<String>,

        /// Stream tokens
        #[arg(long)]
        stream: bool,

        /// Continue an existing conversation by ID (UUID)
        #[arg(long, alias = "resume")]
        convo: Option<String>,
    },

    /// Interactive REPL with slash commands
    Repl {
        /// Start in a new conversation
        #[arg(long)]
        fresh: bool,
    },

    /// Models: list/refresh/sync
    Models {
        #[command(subcommand)]
        cmd: ModelsCmd,
    },

    /// Characters: list/get/use
    Characters {
        #[command(subcommand)]
        cmd: CharactersCmd,
    },

    /// Show current settings
    Settings {
        #[command(subcommand)]
        cmd: SettingsCmd,
    },

    /// Clear local cache database
    CacheClear,

    /// Tools: list available tool specs
    Tools {
        #[command(subcommand)]
        cmd: ToolsCmd,
    },

    /// History: list/show/export cached conversations
    History {
        #[command(subcommand)]
        cmd: HistoryCmd,
    },

    /// Config: show/edit settings safely
    Config {
        #[command(subcommand)]
        cmd: ConfigCmd,
    },

    /// Stats: usage and latency summary
    Stats,
}

#[derive(Subcommand, Debug)]
pub enum ModelsCmd {
    List,
    Refresh,
    Diff,
}

#[derive(Subcommand, Debug)]
pub enum CharactersCmd {
    List,
    Get { slug: String },
    Use { slug: String },
    Clear,
}

#[derive(Subcommand, Debug)]
pub enum ToolsCmd {
    List,
}

#[derive(Subcommand, Debug)]
pub enum HistoryCmd {
    List,
    Show {
        id: String,
    },
    Export {
        id: String,
        #[arg(long, default_value = "json")]
        format: String,
    },
}

#[derive(Subcommand, Debug)]
pub enum ConfigCmd {
    Show,
    Path,
    Set { key: String, value: String },
    Clear { key: String },
}

#[derive(Subcommand, Debug)]
pub enum SettingsCmd {
    Show,
    Path,
    List,
    Set { key: String, value: String },
    Reset,
}

pub async fn run(args: Args) -> Result<()> {
    // Initialize tracing subscriber based on verbose flag
    use tracing_subscriber::{fmt, EnvFilter};
    let filter = if args.verbose {
        EnvFilter::try_from_default_env().unwrap_or_else(|_| EnvFilter::new("debug"))
    } else {
        EnvFilter::try_from_default_env().unwrap_or_else(|_| EnvFilter::new("warn"))
    };
    fmt().with_env_filter(filter).init();
    tracing::debug!("Verbose logging enabled");

    let paths = ConfigPaths::discover()?;
    let mut cfg = Config::load_or_create(&paths)?;

    if let Some(b) = args.base_url {
        cfg.base_url = b;
    }
    if let Some(k) = args.api_key {
        cfg.api_key = Some(k);
    }

    let requires_api_key = !matches!(
        args.cmd,
        Command::Settings { .. }
            | Command::CacheClear
            | Command::Tools { .. }
            | Command::History { .. }
            | Command::Config { .. }
            | Command::Stats
    );
    if requires_api_key && cfg.api_key.is_none() {
        return Err(anyhow!(
            "missing API key: set VENICE_API_KEY or configure api_key in {}",
            paths.config_file.display()
        ));
    }

    let cache = if args.no_cache {
        None
    } else {
        Some(Cache::open(&paths)?)
    };

    let client = if requires_api_key {
        Some(VeniceClient::new(
            cfg.base_url.clone(),
            cfg.api_key.clone(),
        )?)
    } else {
        None
    };

    let mut settings = Settings::load_or_create(&paths)?;

    // Tools registry (optional)
    let tool_registry = if let Some(p) = args.tools.as_ref() {
        ToolRegistry::from_file(p)?
    } else {
        ToolRegistry::builtins()
    };

    let policy = ToolRuntimePolicy::from_config(&cfg);

    match args.cmd {
        Command::Chat {
            message,
            model,
            stream,
            convo,
        } => {
            let model = model.unwrap_or_else(|| cfg.default_model.clone());
            let mut cache = cache;
            crate::api::chat::chat_one_shot(
                client.as_ref().expect("client required"),
                cache.as_mut(),
                &cfg,
                &settings,
                &tool_registry,
                &policy,
                &model,
                "session",
                &message,
                stream,
                convo.as_deref(),
                None::<fn(String)>,
            )
            .await
        }
        Command::Repl { fresh } => {
            let mut cache = cache;
            run_repl(
                client.as_ref().expect("client required"),
                cache.as_mut(),
                &mut cfg,
                &mut settings,
                &tool_registry,
                fresh,
            )
            .await
        }
        Command::Models { cmd } => {
            let mut cache = cache.ok_or_else(|| anyhow!("models requires cache enabled"))?;
            match cmd {
                ModelsCmd::List => {
                    crate::api::models::models_list(
                        client.as_ref().expect("client required"),
                        &mut cache,
                        &cfg,
                    )
                    .await
                }
                ModelsCmd::Refresh => {
                    crate::api::models::models_refresh(
                        client.as_ref().expect("client required"),
                        &mut cache,
                        &cfg,
                        true,
                    )
                    .await
                }
                ModelsCmd::Diff => {
                    crate::api::models::models_diff(
                        client.as_ref().expect("client required"),
                        &mut cache,
                        &cfg,
                    )
                    .await
                }
            }
        }
        Command::Characters { cmd } => {
            let mut cache = cache.ok_or_else(|| anyhow!("characters requires cache enabled"))?;
            match cmd {
                CharactersCmd::List => {
                    crate::api::characters::characters_list(
                        client.as_ref().expect("client required"),
                        &mut cache,
                        &cfg,
                    )
                    .await
                }
                CharactersCmd::Get { slug } => {
                    crate::api::characters::characters_get(
                        client.as_ref().expect("client required"),
                        &slug,
                    )
                    .await
                }
                CharactersCmd::Use { slug } => {
                    cfg.venice_parameters.character_slug = Some(slug);
                    cfg.save(&paths)?;
                    println!("Character set.");
                    Ok(())
                }
                CharactersCmd::Clear => {
                    cfg.venice_parameters.character_slug = None;
                    cfg.save(&paths)?;
                    println!("Character cleared.");
                    Ok(())
                }
            }
        }
        Command::Settings { cmd } => match cmd {
            SettingsCmd::Show => {
                println!("{}", settings.to_pretty_json()?);
                Ok(())
            }
            SettingsCmd::Path => {
                let path = Settings::path(&paths)?;
                println!("{}", path.display());
                Ok(())
            }
            SettingsCmd::List => {
                for (key, value) in settings.list() {
                    println!("{key}\t{value}");
                }
                Ok(())
            }
            SettingsCmd::Set { key, value } => {
                let enabled = parse_bool(&value)?;
                settings.set_bool(&key, enabled)?;
                settings.save(&paths)?;
                println!("Settings updated: {key}");
                Ok(())
            }
            SettingsCmd::Reset => {
                settings = Settings::default();
                settings.save(&paths)?;
                println!("Settings reset.");
                Ok(())
            }
        },
        Command::CacheClear => {
            if let Some(mut c) = cache {
                c.clear_all()?;
                println!("Cache cleared.");
                Ok(())
            } else {
                Ok(())
            }
        }
        Command::Tools { cmd } => match cmd {
            ToolsCmd::List => {
                let specs = tool_registry.specs();
                if specs.is_empty() {
                    println!("No tools available.");
                    return Ok(());
                }
                for spec in specs {
                    let name = spec.function.name;
                    let desc = spec.function.description.unwrap_or_default();
                    let kind = if tool_registry.has_handler(&name) {
                        "builtin"
                    } else {
                        "declared-only"
                    };
                    if desc.is_empty() {
                        println!("{name}\t{kind}");
                    } else {
                        println!("{name}\t{kind}\t{desc}");
                    }
                }
                Ok(())
            }
        },
        Command::History { cmd } => {
            let cache = cache.ok_or_else(|| anyhow!("history requires cache enabled"))?;
            match cmd {
                HistoryCmd::List => history::print_history_list(&cache),
                HistoryCmd::Show { id } => history::print_history_show(&cache, &id),
                HistoryCmd::Export { id, format } => {
                    let fmt = ExportFormat::parse(&format).ok_or_else(|| anyhow!("bad format"))?;
                    let out = history::export_history(&cache, &id, fmt)?;
                    println!("{out}");
                    Ok(())
                }
            }
        }
        Command::Config { cmd } => match cmd {
            ConfigCmd::Show => {
                println!("{}", cfg.redacted_pretty_toml()?);
                Ok(())
            }
            ConfigCmd::Path => {
                println!("{}", paths.config_file.display());
                Ok(())
            }
            ConfigCmd::Set { key, value } => {
                apply_config_set(&mut cfg, &key, &value)?;
                cfg.save(&paths)?;
                println!("Config updated: {key}");
                Ok(())
            }
            ConfigCmd::Clear { key } => {
                apply_config_clear(&mut cfg, &key)?;
                cfg.save(&paths)?;
                println!("Config cleared: {key}");
                Ok(())
            }
        },
        Command::Stats => {
            let cache = cache.ok_or_else(|| anyhow!("stats requires cache enabled"))?;
            stats::print_stats(&cache)?;
            Ok(())
        }
    }
}

fn apply_config_set(cfg: &mut Config, key: &str, value: &str) -> Result<()> {
    match key {
        "base_url" => cfg.base_url = value.to_string(),
        "api_key" => cfg.api_key = Some(value.to_string()),
        "default_model" => cfg.default_model = value.to_string(),
        "system_prompt" => cfg.system_prompt = Some(value.to_string()),
        "character_slug" => cfg.venice_parameters.character_slug = Some(value.to_string()),
        "include_venice_system_prompt" => {
            cfg.venice_parameters.include_venice_system_prompt = parse_bool(value)?
        }
        "parallel_tool_calls" => {
            cfg.venice_parameters.parallel_tool_calls = parse_bool(value)?;
        }
        "models_ttl_hours" => {
            cfg.models_ttl_hours = value
                .parse()
                .map_err(|_| anyhow!("models_ttl_hours must be an integer"))?
        }
        "characters_ttl_hours" => {
            cfg.characters_ttl_hours = value
                .parse()
                .map_err(|_| anyhow!("characters_ttl_hours must be an integer"))?
        }
        "max_tool_loops" => {
            cfg.max_tool_loops = value
                .parse()
                .map_err(|_| anyhow!("max_tool_loops must be an integer"))?
        }
        "tool_exec_timeout_secs" => {
            cfg.tool_exec_timeout_secs = value
                .parse()
                .map_err(|_| anyhow!("tool_exec_timeout_secs must be an integer"))?
        }
        "tool_result_max_bytes" => {
            cfg.tool_result_max_bytes = value
                .parse()
                .map_err(|_| anyhow!("tool_result_max_bytes must be an integer"))?
        }
        "tool_loop" => {
            cfg.tool_policy.enable_tool_loop = parse_bool(value)?;
        }
        "allow_exec_tools" => {
            cfg.tool_policy.allow_exec_tools = parse_bool(value)?;
        }
        "allowed_exec" => {
            cfg.tool_policy.allowed_exec = parse_csv_list(value);
        }
        "prompt_cache_key" => cfg.venice_parameters.prompt_cache_key = Some(value.to_string()),
        _ => return Err(anyhow!("unsupported config key: {key}")),
    }
    Ok(())
}

fn apply_config_clear(cfg: &mut Config, key: &str) -> Result<()> {
    match key {
        "api_key" => cfg.api_key = None,
        "system_prompt" => cfg.system_prompt = None,
        "character_slug" => cfg.venice_parameters.character_slug = None,
        "prompt_cache_key" => cfg.venice_parameters.prompt_cache_key = None,
        "include_venice_system_prompt" => {
            cfg.venice_parameters.include_venice_system_prompt =
                crate::config::VeniceParameters::default().include_venice_system_prompt;
        }
        "parallel_tool_calls" => {
            cfg.venice_parameters.parallel_tool_calls =
                crate::config::VeniceParameters::default().parallel_tool_calls;
        }
        "tool_loop" => {
            cfg.tool_policy.enable_tool_loop =
                crate::config::ToolPolicy::default().enable_tool_loop;
        }
        "allow_exec_tools" => {
            cfg.tool_policy.allow_exec_tools =
                crate::config::ToolPolicy::default().allow_exec_tools;
        }
        "allowed_exec" => cfg.tool_policy.allowed_exec.clear(),
        "max_tool_loops" => {
            cfg.max_tool_loops = default_max_tool_loops();
        }
        "tool_exec_timeout_secs" => {
            cfg.tool_exec_timeout_secs = default_tool_exec_timeout_secs();
        }
        "tool_result_max_bytes" => {
            cfg.tool_result_max_bytes = default_tool_result_max_bytes();
        }
        _ => return Err(anyhow!("unsupported config key: {key}")),
    }
    Ok(())
}

pub fn parse_bool(value: &str) -> Result<bool> {
    match value.to_ascii_lowercase().as_str() {
        "true" | "1" | "yes" | "on" => Ok(true),
        "false" | "0" | "no" | "off" => Ok(false),
        _ => Err(anyhow!("expected boolean (true/false)")),
    }
}

fn parse_csv_list(value: &str) -> Vec<String> {
    value
        .split(',')
        .map(|s| s.trim())
        .filter(|s| !s.is_empty())
        .map(|s| s.to_string())
        .collect()
}
