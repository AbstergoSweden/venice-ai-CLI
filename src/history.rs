use crate::api::chat::{Message, Role};
use crate::cache::{Cache, ConversationRecord};
use anyhow::{anyhow, Result};
use serde_json::json;
use uuid::Uuid;

#[derive(Debug, Clone, Copy)]
pub enum ExportFormat {
    Json,
    Md,
}

impl ExportFormat {
    pub fn parse(s: &str) -> Option<Self> {
        match s.to_ascii_lowercase().as_str() {
            "json" => Some(Self::Json),
            "md" | "markdown" => Some(Self::Md),
            _ => None,
        }
    }
}

pub fn print_history_list(cache: &Cache) -> Result<()> {
    let entries = cache.convo_list()?;
    if entries.is_empty() {
        println!("No conversations found.");
        return Ok(());
    }
    for c in entries {
        let model = c.model.unwrap_or_else(|| "-".to_string());
        let slug = c.character_slug.unwrap_or_else(|| "-".to_string());
        println!(
            "{}\t{}\t{}\t{}\t{}\t{}",
            c.id, c.created_at, c.message_count, c.title, model, slug
        );
    }
    Ok(())
}

pub fn print_history_show(cache: &Cache, id: &str) -> Result<()> {
    let convo = convo_record(cache, id)?;
    println!("Conversation: {}", convo.id);
    println!("Title: {}", convo.title);
    println!("Created: {}", convo.created_at);
    if let Some(model) = convo.model.as_ref() {
        println!("Model: {model}");
    }
    if let Some(slug) = convo.character_slug.as_ref() {
        println!("Character: {slug}");
    }

    let messages = cache.convo_messages(parse_uuid(id)?)?;
    for msg in messages {
        let role = role_to_str(&msg.role);
        let content = format_message_content(&msg);
        println!("[{}] {}", role, content);
    }
    Ok(())
}

pub fn export_history(cache: &Cache, id: &str, format: ExportFormat) -> Result<String> {
    let convo = convo_record(cache, id)?;
    let messages = cache.convo_messages(parse_uuid(id)?)?;
    match format {
        ExportFormat::Json => export_json(convo, messages),
        ExportFormat::Md => Ok(export_md(convo, messages)),
    }
}

fn parse_uuid(id: &str) -> Result<Uuid> {
    Uuid::parse_str(id).map_err(|e| anyhow!("invalid conversation id: {e}"))
}

fn convo_record(cache: &Cache, id: &str) -> Result<ConversationRecord> {
    let convo = cache.convo_get(parse_uuid(id)?)?;
    convo.ok_or_else(|| anyhow!("conversation not found: {id}"))
}

fn role_to_str(r: &Role) -> &'static str {
    match r {
        Role::System => "system",
        Role::Developer => "developer",
        Role::User => "user",
        Role::Assistant => "assistant",
        Role::Tool => "tool",
    }
}

fn format_message_content(msg: &Message) -> String {
    match msg.content.as_ref() {
        Some(v) if v.is_string() => v.as_str().unwrap_or("").to_string(),
        Some(v) => v.to_string(),
        None => "".to_string(),
    }
}

fn export_json(convo: ConversationRecord, messages: Vec<Message>) -> Result<String> {
    let payload = json!({
        "conversation": {
            "id": convo.id,
            "title": convo.title,
            "created_at": convo.created_at,
            "model": convo.model,
            "character_slug": convo.character_slug,
            "parameters_json": convo.parameters_json,
        },
        "messages": messages,
    });
    Ok(serde_json::to_string_pretty(&payload)?)
}

fn export_md(convo: ConversationRecord, messages: Vec<Message>) -> String {
    let mut out = String::new();
    out.push_str(&format!("# Conversation {}\n\n", convo.id));
    out.push_str(&format!("- Title: {}\n", convo.title));
    out.push_str(&format!("- Created: {}\n", convo.created_at));
    if let Some(model) = convo.model {
        out.push_str(&format!("- Model: {}\n", model));
    }
    if let Some(slug) = convo.character_slug {
        out.push_str(&format!("- Character: {}\n", slug));
    }
    out.push('\n');
    out.push_str("## Messages\n\n");
    for msg in messages {
        let role = role_to_str(&msg.role);
        let content = format_message_content(&msg);
        out.push_str(&format!("**{}**: {}\n\n", role, content));
    }
    out
}
