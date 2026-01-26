use crate::api::chat::chat_one_shot;
use crate::api::VeniceClient;
use crate::cache::Cache;
use crate::config::{Config, ConfigPaths};
use crate::history::{self, ExportFormat};
use crate::settings::Settings;
use crate::slash::{self, Slash};
use crate::stats;
use crate::tools::{ToolRegistry, ToolRuntimePolicy};
use anyhow::Result;
use rustyline::error::ReadlineError;
use rustyline::Config as RustyConfig;
use rustyline::CompletionType;
use rustyline::Editor;
use uuid::Uuid;

use crate::repl_helper::VeniceHelper;

pub async fn run_repl(
    client: &VeniceClient,
    mut cache: Option<&mut Cache>,
    cfg: &mut Config,
    settings: &mut Settings,
    tools: &ToolRegistry,
    fresh: bool,
) -> Result<()> {
    if let Some(c) = cache.as_ref() {
        c.ensure_schema()?;
    }

    let mut policy = ToolRuntimePolicy::from_config(cfg);
    
    let r_config = RustyConfig::builder()
        .completion_type(CompletionType::List)
        .build();
    let mut editor = Editor::with_config(r_config)?;
    editor.set_helper(Some(VeniceHelper));

    println!("Venice REPL. Type /exit to quit.");
    println!("Slash: /help /init /settings [show|list|set|path] /system_prompt <text>|save|clear /character list|use|set|clear /model list|use /models refresh /tools list|on|off /history list|show|export /stats");

    let mut convo = Uuid::new_v4();
    let mut resumed = false;
    if let Some(c) = cache.as_ref() {
        if !fresh {
            if let Some(id) = c.convo_latest()? {
                convo = id;
                resumed = true;
            }
        }
        if !resumed {
            c.convo_create(convo, "repl")?;
        }
    }
    if resumed {
        println!("Resumed conversation: {convo}");
    } else if fresh {
        println!("New conversation: {convo}");
    }
    loop {
        match editor.readline("venice> ") {
            Ok(line) => {
                let trimmed = line.trim();
                if trimmed.is_empty() {
                    continue;
                }
                editor.add_history_entry(trimmed)?;

                if trimmed.starts_with('/') {
                    match slash::parse(trimmed) {
                        Slash::Exit => break,
                        Slash::Help => {
                            println!("Commands:");
                            println!("  /help");
                            println!("  /init");
                            println!("  /settings [show|list|set <key> <true|false>|path]");
                            println!("  /system_prompt <text>|save|clear");
                            println!("  /character list|use|set|clear");
                            println!("  /model list|use <id>");
                            println!("  /models refresh");
                            println!("  /tools list|on|off");
                            println!("  /history list|show|export");
                            println!("  /stats");
                        }
                        Slash::Init => {
                            convo = Uuid::new_v4();
                            if let Some(c) = cache.as_ref() {
                                c.convo_create(convo, "repl")?;
                            }
                            println!("New conversation: {convo}");
                        }
                        Slash::SettingsShow => {
                            println!("{}", settings.to_pretty_json()?);
                        }
                        Slash::SettingsList => {
                            for (key, value) in settings.list() {
                                println!("{key}\t{value}");
                            }
                        }
                        Slash::SettingsSet { key, value } => {
                            let enabled = crate::cli::parse_bool(&value)?;
                            settings.set_bool(&key, enabled)?;
                            let paths = ConfigPaths::discover()?;
                            settings.save(&paths)?;
                            println!("Settings updated: {key}");
                        }
                        Slash::SettingsPath => {
                            let paths = ConfigPaths::discover()?;
                            let path = Settings::path(&paths)?;
                            println!("{}", path.display());
                        }
                        Slash::SystemPrompt(s) => {
                            cfg.system_prompt = if s.trim().is_empty() { None } else { Some(s) };
                            println!("System prompt updated for this session.");
                        }
                        Slash::SystemPromptSave => {
                            let paths = ConfigPaths::discover()?;
                            cfg.save(&paths)?;
                            println!("System prompt saved.");
                        }
                        Slash::SystemPromptClear => {
                            cfg.system_prompt = None;
                            println!("System prompt cleared for this session.");
                        }
                        Slash::CharacterList => {
                            if let Some(c) = cache.as_deref_mut() {
                                crate::api::characters::characters_list(client, c, cfg).await?;
                            } else {
                                println!("cache disabled; cannot store characters list");
                            }
                        }
                        Slash::CharacterUse(slug) => {
                            if slug.trim().is_empty() {
                                println!("Usage: /character use <slug>");
                                println!("Usage: /character set <slug>");
                            } else {
                                cfg.venice_parameters.character_slug = Some(slug);
                                let paths = ConfigPaths::discover()?;
                                cfg.save(&paths)?;
                                println!("Character set.");
                            }
                        }
                        Slash::CharacterClear => {
                            cfg.venice_parameters.character_slug = None;
                            let paths = ConfigPaths::discover()?;
                            cfg.save(&paths)?;
                            println!("Character cleared.");
                        }
                        Slash::ModelList => {
                            if let Some(c) = cache.as_deref_mut() {
                                crate::api::models::models_list(client, c, cfg).await?;
                            } else {
                                println!("cache disabled; cannot list models");
                            }
                        }
                        Slash::ModelUse(model_id) => {
                            if model_id.trim().is_empty() {
                                println!("Usage: /model use <id>");
                            } else {
                                if let Some(c) = cache.as_deref_mut() {
                                    if let Err(err) =
                                        crate::api::models::models_refresh(client, c, cfg, false)
                                            .await
                                    {
                                        eprintln!("models refresh failed: {err}");
                                    }
                                    if !crate::api::models::models_contains(c, &model_id)? {
                                        eprintln!("warning: model not found in cache: {model_id}");
                                    }
                                }
                                cfg.default_model = model_id.clone();
                                let paths = ConfigPaths::discover()?;
                                cfg.save(&paths)?;
                                println!("Default model set: {model_id}");
                            }
                        }
                        Slash::ModelsRefresh => {
                            if let Some(c) = cache.as_deref_mut() {
                                crate::api::models::models_refresh(client, c, cfg, true).await?;
                                println!("Models refreshed.");
                            } else {
                                println!("cache disabled; cannot store models");
                            }
                        }
                        Slash::ToolsList => {
                            let specs = tools.specs();
                            if specs.is_empty() {
                                println!("No tools available.");
                            } else {
                                for spec in specs {
                                    let name = spec.function.name;
                                    let desc = spec.function.description.unwrap_or_default();
                                    let kind = if tools.has_handler(&name) {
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
                            }
                        }
                        Slash::ToolsOn => {
                            cfg.tool_policy.enable_tool_loop = true;
                            policy.enable_tool_loop = true;
                            let paths = ConfigPaths::discover()?;
                            cfg.save(&paths)?;
                            println!("Tool loop enabled.");
                        }
                        Slash::ToolsOff => {
                            cfg.tool_policy.enable_tool_loop = false;
                            policy.enable_tool_loop = false;
                            let paths = ConfigPaths::discover()?;
                            cfg.save(&paths)?;
                            println!("Tool loop disabled.");
                        }
                        Slash::HistoryList => {
                            if let Some(c) = cache.as_deref() {
                                history::print_history_list(c)?;
                            } else {
                                println!("cache disabled; history unavailable");
                            }
                        }
                        Slash::HistoryShow(id) => {
                            if let Some(c) = cache.as_deref() {
                                history::print_history_show(c, &id)?;
                            } else {
                                println!("cache disabled; history unavailable");
                            }
                        }
                        Slash::HistoryExport { id, format } => {
                            if let Some(c) = cache.as_deref() {
                                let fmt = format
                                    .as_deref()
                                    .and_then(ExportFormat::parse)
                                    .unwrap_or(ExportFormat::Json);
                                let out = history::export_history(c, &id, fmt)?;
                                println!("{out}");
                            } else {
                                println!("cache disabled; history unavailable");
                            }
                        }
                        Slash::Stats => {
                            if let Some(c) = cache.as_deref() {
                                stats::print_stats(c)?;
                            } else {
                                println!("cache disabled; stats unavailable");
                            }
                        }
                        Slash::Unknown(x) => {
                            if x == "/character use" {
                                println!("Usage: /character use <slug>");
                                println!("Usage: /character set <slug>");
                            } else if x == "/model use" {
                                println!("Usage: /model use <id>");
                            } else if x == "/history show" {
                                println!("Usage: /history show <conversation_id>");
                            } else if x == "/history export" {
                                println!("Usage: /history export <conversation_id> [json|md]");
                            } else if x == "/settings set" {
                                println!("Usage: /settings set <key> <true|false>");
                            } else {
                                println!("Unknown slash command: {x}");
                            }
                        }
                    }
                    continue;
                }

                // Normal message => chat_one_shot continuing convo
                chat_one_shot(
                    client,
                    cache.as_deref_mut(),
                    cfg,
                    settings,
                    tools,
                    &policy,
                    &cfg.default_model,
                    "repl",
                    trimmed,
                    false,
                    Some(&convo.to_string()),
                    None::<fn(String)>,
                )
                .await?;
            }
            Err(ReadlineError::Interrupted) | Err(ReadlineError::Eof) => break,
            Err(e) => return Err(anyhow::anyhow!(e)),
        }
    }

    Ok(())
}
