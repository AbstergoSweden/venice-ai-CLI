#[derive(Debug, Clone)]
pub enum Slash {
    Init,
    Exit,
    Settings,
    SystemPrompt(String),
    CharacterList,
    CharacterUse(String),
    CharacterClear,
    ModelsRefresh,
    ToolsOn,
    ToolsOff,
    Unknown(String),
}

pub fn parse(line: &str) -> Slash {
    let s = line.trim();
    let mut parts = s.split_whitespace();
    let cmd = parts.next().unwrap_or("");
    match cmd {
        "/init" => Slash::Init,
        "/exit" | "/quit" => Slash::Exit,
        "/settings" => Slash::Settings,
        "/system_prompt" => Slash::SystemPrompt(parts.collect::<Vec<_>>().join(" ")),
        "/character" => match parts.next().unwrap_or("") {
            "list" => Slash::CharacterList,
            "use" => {
                let slug = parts.next().unwrap_or("").to_string();
                if slug.is_empty() {
                    Slash::CharacterUse("".to_string())
                } else {
                    Slash::CharacterUse(slug)
                }
            },
            "clear" => Slash::CharacterClear,
            other => Slash::Unknown(format!("/character {other}")),
        },
        "/models" => match parts.next().unwrap_or("") {
            "refresh" => Slash::ModelsRefresh,
            other => Slash::Unknown(format!("/models {other}")),
        },
        "/tools" => match parts.next().unwrap_or("") {
            "on" => Slash::ToolsOn,
            "off" => Slash::ToolsOff,
            other => Slash::Unknown(format!("/tools {other}")),
        },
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

        match parse("/character use alice") {
            Slash::CharacterUse(slug) => assert_eq!(slug, "alice"),
            other => panic!("expected CharacterUse, got {:?}", other),
        }
    }
}
