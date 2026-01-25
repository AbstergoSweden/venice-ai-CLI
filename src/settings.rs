use crate::config::ConfigPaths;
use anyhow::{anyhow, Context, Result};
use serde::{Deserialize, Serialize};
use std::fs;
use std::path::PathBuf;

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Settings {
    #[serde(rename = "$version")]
    pub version: u32,
    pub security: SecuritySettings,
    pub ui: UiSettings,
    pub tools: ToolsSettings,
    pub context: ContextSettings,
    pub general: GeneralSettings,
    pub output: OutputSettings,
    pub model: ModelSettings,
    pub experimental: ExperimentalSettings,
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            version: 2,
            security: SecuritySettings::default(),
            ui: UiSettings::default(),
            tools: ToolsSettings::default(),
            context: ContextSettings::default(),
            general: GeneralSettings::default(),
            output: OutputSettings::default(),
            model: ModelSettings::default(),
            experimental: ExperimentalSettings::default(),
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SecuritySettings {
    pub auth: AuthSettings,
}

impl Default for SecuritySettings {
    fn default() -> Self {
        Self {
            auth: AuthSettings::default(),
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AuthSettings {
    pub qwen_oauth: bool,
}

impl Default for AuthSettings {
    fn default() -> Self {
        Self { qwen_oauth: true }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct UiSettings {
    pub show_status_in_title: bool,
    pub show_memory_usage: bool,
    pub hide_tips: bool,
    pub hide_banner: bool,
    pub footer: UiFooterSettings,
    pub hide_footer: bool,
    pub enable_welcome_back: bool,
    pub enable_user_feedback: bool,
}

impl Default for UiSettings {
    fn default() -> Self {
        Self {
            show_status_in_title: true,
            show_memory_usage: true,
            hide_tips: false,
            hide_banner: false,
            footer: UiFooterSettings::default(),
            hide_footer: false,
            enable_welcome_back: true,
            enable_user_feedback: false,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct UiFooterSettings {
    pub hide_model_info: bool,
}

impl Default for UiFooterSettings {
    fn default() -> Self {
        Self {
            hide_model_info: false,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ToolsSettings {
    pub shell: ShellSettings,
    pub auto_accept: bool,
    pub use_ripgrep: bool,
    pub use_builtin_ripgrep: bool,
}

impl Default for ToolsSettings {
    fn default() -> Self {
        Self {
            shell: ShellSettings::default(),
            auto_accept: false,
            use_ripgrep: true,
            use_builtin_ripgrep: true,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ShellSettings {
    pub show_color: bool,
    pub enable_interactive_shell: bool,
}

impl Default for ShellSettings {
    fn default() -> Self {
        Self {
            show_color: true,
            enable_interactive_shell: true,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ContextSettings {
    pub file_filtering: FileFilteringSettings,
}

impl Default for ContextSettings {
    fn default() -> Self {
        Self {
            file_filtering: FileFilteringSettings::default(),
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct FileFilteringSettings {
    pub respect_git_ignore: bool,
}

impl Default for FileFilteringSettings {
    fn default() -> Self {
        Self {
            respect_git_ignore: false,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct GeneralSettings {
    pub vim_mode: bool,
    pub disable_auto_update: bool,
    pub debug_keystroke_logging: bool,
    pub terminal_bell: bool,
}

impl Default for GeneralSettings {
    fn default() -> Self {
        Self {
            vim_mode: false,
            disable_auto_update: false,
            debug_keystroke_logging: false,
            terminal_bell: true,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct OutputSettings {
    pub text_format: bool,
}

impl Default for OutputSettings {
    fn default() -> Self {
        Self { text_format: true }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ModelSettings {
    pub skip_loop_detection: bool,
    pub enable_open_ai_logging: bool,
    pub track_usage: bool,
}

impl Default for ModelSettings {
    fn default() -> Self {
        Self {
            skip_loop_detection: false,
            enable_open_ai_logging: false,
            track_usage: true,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ExperimentalSettings {
    pub vision_model_preview: bool,
}

impl Default for ExperimentalSettings {
    fn default() -> Self {
        Self {
            vision_model_preview: true,
        }
    }
}

impl Settings {
    pub fn path(paths: &ConfigPaths) -> Result<PathBuf> {
        let dir = paths
            .config_file
            .parent()
            .ok_or_else(|| anyhow!("failed to resolve config directory"))?;
        Ok(dir.join("settings.json"))
    }

    pub fn load_or_create(paths: &ConfigPaths) -> Result<Self> {
        let path = Self::path(paths)?;
        if path.exists() {
            let text = fs::read_to_string(&path)?;
            let settings: Settings = serde_json::from_str(&text)
                .with_context(|| format!("failed to parse settings: {}", path.display()))?;
            Ok(settings)
        } else {
            let settings = Settings::default();
            settings.save(paths)?;
            Ok(settings)
        }
    }

    pub fn save(&self, paths: &ConfigPaths) -> Result<()> {
        let path = Self::path(paths)?;
        let text = serde_json::to_string_pretty(self)?;
        fs::write(&path, text)?;
        Ok(())
    }

    pub fn to_pretty_json(&self) -> Result<String> {
        Ok(serde_json::to_string_pretty(self)?)
    }

    pub fn set_bool(&mut self, key: &str, value: bool) -> Result<()> {
        match key {
            "security.auth.qwenOauth" => self.security.auth.qwen_oauth = value,
            "ui.showStatusInTitle" => self.ui.show_status_in_title = value,
            "ui.showMemoryUsage" => self.ui.show_memory_usage = value,
            "ui.hideTips" => self.ui.hide_tips = value,
            "ui.hideBanner" => self.ui.hide_banner = value,
            "ui.footer.hideModelInfo" => self.ui.footer.hide_model_info = value,
            "ui.hideFooter" => self.ui.hide_footer = value,
            "ui.enableWelcomeBack" => self.ui.enable_welcome_back = value,
            "ui.enableUserFeedback" => self.ui.enable_user_feedback = value,
            "tools.shell.showColor" => self.tools.shell.show_color = value,
            "tools.shell.enableInteractiveShell" => self.tools.shell.enable_interactive_shell = value,
            "tools.autoAccept" => self.tools.auto_accept = value,
            "tools.useRipgrep" => self.tools.use_ripgrep = value,
            "tools.useBuiltinRipgrep" => self.tools.use_builtin_ripgrep = value,
            "context.fileFiltering.respectGitIgnore" => {
                self.context.file_filtering.respect_git_ignore = value
            }
            "general.vimMode" => self.general.vim_mode = value,
            "general.disableAutoUpdate" => self.general.disable_auto_update = value,
            "general.debugKeystrokeLogging" => self.general.debug_keystroke_logging = value,
            "general.terminalBell" => self.general.terminal_bell = value,
            "output.textFormat" => self.output.text_format = value,
            "model.skipLoopDetection" => self.model.skip_loop_detection = value,
            "model.enableOpenAILogging" => self.model.enable_open_ai_logging = value,
            "model.trackUsage" => self.model.track_usage = value,
            "experimental.visionModelPreview" => self.experimental.vision_model_preview = value,
            _ => return Err(anyhow!("unsupported setting key: {key}")),
        }
        Ok(())
    }

    pub fn list(&self) -> Vec<(String, bool)> {
        vec![
            ("security.auth.qwenOauth".to_string(), self.security.auth.qwen_oauth),
            ("ui.showStatusInTitle".to_string(), self.ui.show_status_in_title),
            ("ui.showMemoryUsage".to_string(), self.ui.show_memory_usage),
            ("ui.hideTips".to_string(), self.ui.hide_tips),
            ("ui.hideBanner".to_string(), self.ui.hide_banner),
            ("ui.footer.hideModelInfo".to_string(), self.ui.footer.hide_model_info),
            ("ui.hideFooter".to_string(), self.ui.hide_footer),
            ("ui.enableWelcomeBack".to_string(), self.ui.enable_welcome_back),
            ("ui.enableUserFeedback".to_string(), self.ui.enable_user_feedback),
            ("tools.shell.showColor".to_string(), self.tools.shell.show_color),
            (
                "tools.shell.enableInteractiveShell".to_string(),
                self.tools.shell.enable_interactive_shell,
            ),
            ("tools.autoAccept".to_string(), self.tools.auto_accept),
            ("tools.useRipgrep".to_string(), self.tools.use_ripgrep),
            ("tools.useBuiltinRipgrep".to_string(), self.tools.use_builtin_ripgrep),
            (
                "context.fileFiltering.respectGitIgnore".to_string(),
                self.context.file_filtering.respect_git_ignore,
            ),
            ("general.vimMode".to_string(), self.general.vim_mode),
            (
                "general.disableAutoUpdate".to_string(),
                self.general.disable_auto_update,
            ),
            (
                "general.debugKeystrokeLogging".to_string(),
                self.general.debug_keystroke_logging,
            ),
            ("general.terminalBell".to_string(), self.general.terminal_bell),
            ("output.textFormat".to_string(), self.output.text_format),
            ("model.skipLoopDetection".to_string(), self.model.skip_loop_detection),
            (
                "model.enableOpenAILogging".to_string(),
                self.model.enable_open_ai_logging,
            ),
            ("model.trackUsage".to_string(), self.model.track_usage),
            (
                "experimental.visionModelPreview".to_string(),
                self.experimental.vision_model_preview,
            ),
        ]
    }
}
