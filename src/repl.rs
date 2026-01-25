use crate::api::chat::chat_one_shot;
use crate::api::VeniceClient;
use crate::cache::Cache;
use crate::config::{Config, ConfigPaths};
use crate::slash::{self, Slash};
use crate::tools::{ToolRegistry, ToolRuntimePolicy};
use anyhow::{anyhow, Result};
use rustyline::error::ReadlineError;
use rustyline::DefaultEditor;
use uuid::Uuid;

pub async fn run_repl(
    client: &VeniceClient,
    mut cache: Option<&mut Cache>,
    cfg: &mut Config,
    tools: &ToolRegistry,
    fresh: bool,
) -> Result<()> {
    if let Some(c) = cache.as_ref() {
        c.ensure_schema()?;
    }

    let mut policy = ToolRuntimePolicy::from_config(cfg);
    let mut editor = DefaultEditor::new()?;
    println!("Venice REPL. Type /exit to quit.");
    println!("Slash: /init /settings /system_prompt /character list|use|clear /models refresh /tools on|off");

    let mut convo = Uuid::new_v4();
    if !fresh {
        if let Some(c) = cache.as_ref() {
            c.convo_create(convo, "repl")?;
        }
    }
    loop {
        match editor.readline("venice> ") {
            Ok(line) => {
                let trimmed: &str = line.trim();
                if trimmed.is_empty() {
                    continue;
                }
                editor.add_history_entry(trimmed)?;

                if trimmed.starts_with('/') {
                    match slash::parse(trimmed) {
                        Slash::Exit => break,
                        Slash::Init => {
                            convo = Uuid::new_v4();
                            if let Some(c) = cache.as_ref() {
                                c.convo_create(convo, "repl")?;
                            }
                            println!("New conversation: {convo}");
                        }
                        Slash::Settings => {
                            println!("{}", cfg.redacted_pretty_toml()?);
                        }
                        Slash::SystemPrompt(s) => {
                            cfg.system_prompt = if s.trim().is_empty() { None } else { Some(s) };
                            let paths = ConfigPaths::discover()?;
                            cfg.save(&paths)?;
                            println!("System prompt updated.");
                        }
                        Slash::CharacterList => {
                            if let Some(c) = cache.as_deref_mut() {
                                crate::api::characters::characters_list(client, c).await?;
                            } else {
                                println!("cache disabled; cannot store characters list");
                            }
                        }
                        Slash::CharacterUse(slug) => {
                            if slug.trim().is_empty() {
                                println!("Usage: /character use <slug>");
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
                        Slash::ModelsRefresh => {
                            if let Some(c) = cache.as_deref_mut() {
                                crate::api::models::models_refresh(client, c, cfg, true).await?;
                                println!("Models refreshed.");
                            } else {
                                println!("cache disabled; cannot store models");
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
                        Slash::Unknown(x) => {
                            println!("Unknown slash command: {x}");
                        }
                    }
                    continue;
                }

                // Normal message => chat_one_shot continuing convo
                chat_one_shot(
                    client,
                    cache.as_deref_mut(),
                    cfg,
                    tools,
                    &policy,
                    &cfg.default_model,
                    trimmed,
                    false,
                    Some(&convo.to_string()),
                )
                .await?;
            }
            Err(ReadlineError::Interrupted) | Err(ReadlineError::Eof) => break,
            Err(e) => return Err(anyhow!(e)),
        }
    }

    Ok(())
}
