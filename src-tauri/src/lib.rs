use venice_ai_cli::{
    api::{chat::chat_one_shot, models::list_models, VeniceClient},
    cache::Cache,
    config::{Config, ConfigPaths},
    settings::Settings,
    tools::{ToolRegistry, ToolRuntimePolicy},
};
use tauri::{AppHandle, Emitter};

#[tauri::command]
fn greet(name: &str) -> String {
    format!("Hello, {}! Welcome to Venice AI Desktop.", name)
}

#[tauri::command]
async fn get_models() -> Result<Vec<venice_ai_cli::api::models::Model>, String> {
    let paths = ConfigPaths::discover().map_err(|e| e.to_string())?;
    let cfg = Config::load_or_create(&paths).map_err(|e| e.to_string())?;
    let mut cache = Cache::open(&paths).map_err(|e| e.to_string())?;
    let client = VeniceClient::new(cfg.base_url.clone(), cfg.api_key.clone())
        .map_err(|e| e.to_string())?;
    
    let models = list_models(&client, &mut cache, &cfg).await.map_err(|e| e.to_string())?;
    Ok(models)
}

#[tauri::command]
async fn start_chat_stream(
    app: AppHandle,
    message: String,
    model: Option<String>,
    convo_id: Option<String>,
) -> Result<String, String> {
    let paths = ConfigPaths::discover().map_err(|e| e.to_string())?;
    let cfg = Config::load_or_create(&paths).map_err(|e| e.to_string())?;
    let settings = Settings::load_or_create(&paths).map_err(|e| e.to_string())?;
    let mut cache = Cache::open(&paths).map_err(|e| e.to_string())?;
    let tool_registry = ToolRegistry::builtins(); 
    let policy = ToolRuntimePolicy::from_config(&cfg);

    let client = VeniceClient::new(
        cfg.base_url.clone(),
        cfg.api_key.clone(),
    ).map_err(|e| e.to_string())?;

    let model_id = model.unwrap_or(cfg.default_model.clone());

    let conversation_id = convo_id.unwrap_or_else(|| uuid::Uuid::new_v4().to_string());
    let current_convo_id = conversation_id.clone();

    let app_handle = app.clone();
    
    chat_one_shot(
        &client,
        Some(&mut cache),
        &cfg,
        &settings,
        &tool_registry,
        &policy,
        &model_id,
        "Desktop Session",
        &message,
        true, // STREAM = TRUE
        Some(&current_convo_id),
        Some(move |token: String| {
            let _ = app_handle.emit("chat-token", token);
        }),
    ).await.map_err(|e| e.to_string())?;

    let _ = app.emit("chat-done", ());
    Ok(conversation_id)
}

#[tauri::command]
async fn get_chat_history(convo_id: String) -> Result<Vec<venice_ai_cli::api::chat::Message>, String> {
    let paths = ConfigPaths::discover().map_err(|e| e.to_string())?;
    // let cfg = Config::load_or_create(&paths).map_err(|e| e.to_string())?; // Not used currently
    let mut cache = Cache::open(&paths).map_err(|e| e.to_string())?;
    
    let uuid = uuid::Uuid::parse_str(&convo_id).map_err(|e| e.to_string())?;
    let messages = cache.convo_messages(uuid).map_err(|e| e.to_string())?;
    Ok(messages)
}

#[tauri::command]
async fn list_conversations() -> Result<Vec<venice_ai_cli::cache::sqlite::ConversationSummary>, String> {
    let paths = ConfigPaths::discover().map_err(|e| e.to_string())?;
    let mut cache = Cache::open(&paths).map_err(|e| e.to_string())?;
    let summaries = cache.convo_list().map_err(|e| e.to_string())?;
    Ok(summaries)
}

#[tauri::command]
async fn get_config() -> Result<Config, String> {
    let paths = ConfigPaths::discover().map_err(|e| e.to_string())?;
    let mut cfg = Config::load_or_create(&paths).map_err(|e| e.to_string())?;
    // Redact key for UI
    if let Some(ref mut key) = cfg.api_key {
        *key = "sk-****".to_string();
    }
    Ok(cfg)
}

#[tauri::command]
async fn save_config(api_key: Option<String>, system_prompt: Option<String>) -> Result<(), String> {
    let paths = ConfigPaths::discover().map_err(|e| e.to_string())?;
    let mut cfg = Config::load_or_create(&paths).map_err(|e| e.to_string())?;
    
    if let Some(key) = api_key {
        if !key.trim().is_empty() && key != "sk-****" {
            cfg.api_key = Some(key.trim().to_string());
        } else if key.trim().is_empty() {
            cfg.api_key = None;
        }
    }
    
    if let Some(prompt) = system_prompt {
        cfg.system_prompt = if prompt.trim().is_empty() { None } else { Some(prompt) };
    }
    
    cfg.save(&paths).map_err(|e| e.to_string())?;
    Ok(())
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_shell::init())
        .plugin(tauri_plugin_dialog::init())
        .invoke_handler(tauri::generate_handler![
            greet, 
            get_models, 
            start_chat_stream, 
            get_chat_history, 
            list_conversations,
            get_config,
            save_config
        ])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
