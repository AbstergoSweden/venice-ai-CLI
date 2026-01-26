#[derive(Debug, Clone)]
pub enum Slash {
    Init,
    Exit,
    Help,
    SettingsShow,
    SettingsList,
    SettingsSet { key: String, value: String },
    SettingsPath,
    SystemPrompt(String),
    SystemPromptSave,
    SystemPromptClear,
    CharacterList,
    CharacterUse(String),
    CharacterClear,
    ModelList,
    ModelUse(String),
    ModelsRefresh,
    ToolsList,
    ToolsOn,
    ToolsOff,
    HistoryList,
    HistoryShow(String),
    HistoryExport { id: String, format: Option<String> },
    Stats,
    Unknown(String),
}

pub const ALL_COMMANDS: &[&str] = &[
    "/help",
    "/init",
    "/exit",
    "/quit",
    "/settings",
    "/system_prompt",
    "/character",
    "/model",
    "/models",
    "/tools",
    "/history",
    "/stats",
];

pub fn parse(line: &str) -> Slash {
    let s = line.trim();
    let mut parts = s.split_whitespace();
    let cmd = parts.next().unwrap_or("");
    match cmd {
        "/init" => Slash::Init,
        "/exit" | "/quit" => Slash::Exit,
        "/help" => Slash::Help,
        "/settings" => match parts.next().unwrap_or("") {
            "" | "show" => Slash::SettingsShow,
            "list" => Slash::SettingsList,
            "path" => Slash::SettingsPath,
            "set" => {
                let key = parts.next().unwrap_or("").to_string();
                let value = parts.next().unwrap_or("").to_string();
                if key.is_empty() || value.is_empty() {
                    Slash::Unknown("/settings set".to_string())
                } else {
                    Slash::SettingsSet { key, value }
                }
            }
            other => Slash::Unknown(format!("/settings {other}")),
        },
        "/system_prompt" => {
            let args: Vec<_> = parts.collect();
            match args.as_slice() {
                ["save"] => Slash::SystemPromptSave,
                ["clear"] => Slash::SystemPromptClear,
                _ => Slash::SystemPrompt(args.join(" ")),
            }
        }
        "/character" => match parts.next().unwrap_or("") {
            "list" => Slash::CharacterList,
            "use" | "set" => match parts.next() {
                Some(slug) => Slash::CharacterUse(slug.to_string()),
                None => Slash::Unknown("/character use".to_string()),
            },
            "clear" => Slash::CharacterClear,
            other => Slash::Unknown(format!("/character {other}")),
        },
        "/model" => match parts.next().unwrap_or("") {
            "list" => Slash::ModelList,
            "use" => match parts.next() {
                Some(id) => Slash::ModelUse(id.to_string()),
                None => Slash::Unknown("/model use".to_string()),
            },
            other => Slash::Unknown(format!("/model {other}")),
        },
        "/models" => match parts.next().unwrap_or("") {
            "refresh" => Slash::ModelsRefresh,
            other => Slash::Unknown(format!("/models {other}")),
        },
        "/tools" => match parts.next().unwrap_or("") {
            "list" => Slash::ToolsList,
            "on" => Slash::ToolsOn,
            "off" => Slash::ToolsOff,
            other => Slash::Unknown(format!("/tools {other}")),
        },
        "/history" => match parts.next().unwrap_or("") {
            "list" => Slash::HistoryList,
            "show" => match parts.next() {
                Some(id) => Slash::HistoryShow(id.to_string()),
                None => Slash::Unknown("/history show".to_string()),
            },
            "export" => match parts.next() {
                Some(id) => Slash::HistoryExport {
                    id: id.to_string(),
                    format: parts.next().map(|s| s.to_string()),
                },
                None => Slash::Unknown("/history export".to_string()),
            },
            other => Slash::Unknown(format!("/history {other}")),
        },
        "/stats" => Slash::Stats,
        other => Slash::Unknown(other.to_string()),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parse_character_use_requires_slug() {
        match parse("/character use") {
            Slash::Unknown(_) => {}
            other => panic!("expected Unknown, got {:?}", other),
        }

        match parse("/character set") {
            Slash::Unknown(_) => {}
            other => panic!("expected Unknown, got {:?}", other),
        }

        match parse("/character use alice") {
            Slash::CharacterUse(slug) => assert_eq!(slug, "alice"),
            other => panic!("expected CharacterUse, got {:?}", other),
        }

        match parse("/character set alice") {
            Slash::CharacterUse(slug) => assert_eq!(slug, "alice"),
            other => panic!("expected CharacterUse, got {:?}", other),
        }
    }
}
