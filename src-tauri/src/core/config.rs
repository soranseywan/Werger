use serde::{Deserialize, Serialize};
use std::fs;
use std::path::PathBuf;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum ProviderKind {
    GoogleFree,
    Gemini,
    OpenaiCompatible,
    Openrouter,
}

impl Default for ProviderKind {
    fn default() -> Self {
        Self::GoogleFree
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum TranslationTone {
    Natural,
    Formal,
    Casual,
    Technical,
}

impl Default for TranslationTone {
    fn default() -> Self {
        Self::Natural
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct LangShortcut {
    pub code: String,
    pub shortcut: String,
}

fn default_lang_shortcuts() -> Vec<LangShortcut> {
    vec![
        LangShortcut { code: "en".to_string(), shortcut: "Alt+1".to_string() },
        LangShortcut { code: "fa".to_string(), shortcut: "Alt+2".to_string() },
        LangShortcut { code: "ckb".to_string(), shortcut: "Alt+3".to_string() },
        LangShortcut { code: "ku".to_string(), shortcut: "Alt+4".to_string() },
    ]
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct AppConfig {
    /// Default native / reading target language (e.g. "fa" Persian or "ckb" Kurdish Sorani).
    /// When selected text is NOT in this language, Mode 1 translates TO this language.
    pub native_lang: String,

    /// Default writing target language (e.g. "en" English, "ckb" Sorani, "ku" Kurmanji).
    /// When selected text IS in `native_lang`, Mode 2 translates TO this language.
    pub target_lang: String,

    /// Primary global shortcut (e.g. "Alt+Shift+Q").
    pub hotkey: String,

    /// Optional secondary global shortcut for instant silent translate-and-replace.
    pub replace_hotkey: String,

    /// Whether the Replace Original Text button & shortcut are enabled.
    pub enable_replace_action: bool,

    /// When Mode 2 fires (selected text is in `native_lang`), automatically paste
    /// the translation over the selected text without waiting for user click.
    pub auto_replace_when_native: bool,

    /// Preserve user's clipboard contents around Ctrl+C capture and Ctrl+V replace.
    pub preserve_clipboard: bool,

    /// Active translation provider.
    pub provider: ProviderKind,

    /// Translation tone (used by AI providers: Gemini / OpenAI-compatible).
    pub tone: TranslationTone,

    /// Optional Gemini API key (Google AI Studio free tier works great).
    pub gemini_api_key: String,
    pub gemini_model: String,

    /// Optional OpenAI-compatible settings (Groq, OpenRouter, DeepSeek, OpenAI, Ollama).
    pub openai_base_url: String,
    pub openai_api_key: String,
    pub openai_model: String,

    pub openrouter_api_key: String,
    pub openrouter_model: String,

    /// UI theme: "system" | "light" | "dark".
    pub theme: String,

    /// UI design system style: "apple" | "fluent2" | "material3".
    pub ui_style: String,

    /// UI language: "fa" | "en" | "ckb" | "ku".
    pub ui_lang: String,

    /// Hide popup automatically when clicking outside.
    pub auto_hide_on_blur: bool,

    /// Launch Werger automatically when Windows starts (HKCU Run key).
    pub launch_at_startup: bool,
    pub auto_install_updates: bool,

    /// Pinned favorite target languages shown as quick-switch pills.
    pub pinned_langs: Vec<String>,

    /// Customizable in-popup shortcuts for instant target-language switching.
    #[serde(default = "default_lang_shortcuts")]
    pub lang_shortcuts: Vec<LangShortcut>,
}

impl Default for AppConfig {
    fn default() -> Self {
        Self {
            native_lang: "fa".to_string(),
            target_lang: "en".to_string(),
            hotkey: "Alt+Shift+Q".to_string(),
            replace_hotkey: String::new(),
            enable_replace_action: true,
            auto_replace_when_native: false,
            preserve_clipboard: true,
            provider: ProviderKind::GoogleFree,
            tone: TranslationTone::Natural,
            gemini_api_key: String::new(),
            gemini_model: "gemini-2.5-flash-lite".to_string(),
            openai_base_url: "https://api.groq.com/openai/v1".to_string(),
            openai_api_key: String::new(),
            openai_model: "llama-3.3-70b-versatile".to_string(),
            openrouter_api_key: String::new(),
            openrouter_model: "openrouter/auto".to_string(),
            theme: "system".to_string(),
            ui_style: "apple".to_string(),
            ui_lang: "en".to_string(),
            auto_hide_on_blur: true,
            launch_at_startup: false,
            auto_install_updates: true,
            pinned_langs: vec![
                "en".to_string(),
                "fa".to_string(),
                "ckb".to_string(),
                "ku".to_string(),
            ],
            lang_shortcuts: default_lang_shortcuts(),
        }
    }
}

impl AppConfig {
    pub fn config_path() -> PathBuf {
        let base = dirs::config_dir().unwrap_or_else(|| PathBuf::from("."));
        base.join("werger").join("config.json")
    }

    pub fn load() -> Self {
        let path = Self::config_path();
        Self::load_from(&path)
    }

    pub fn load_from(path: &PathBuf) -> Self {
        match fs::read_to_string(path) {
            Ok(content) => serde_json::from_str::<AppConfig>(&content).unwrap_or_default(),
            Err(_) => Self::default(),
        }
    }

    pub fn save(&self) -> Result<(), String> {
        let path = Self::config_path();
        self.save_to(&path)
    }

    pub fn save_to(&self, path: &PathBuf) -> Result<(), String> {
        if let Some(parent) = path.parent() {
            fs::create_dir_all(parent).map_err(|e| format!("Failed to create config dir: {e}"))?;
        }
        let json = serde_json::to_string_pretty(self)
            .map_err(|e| format!("Failed to serialize config: {e}"))?;
        fs::write(path, json).map_err(|e| format!("Failed to write config: {e}"))
    }

    /// Clean config summary safe for UI inspection (masks API keys only if needed).
    pub fn ensure_valid(&mut self) {
        if self.native_lang.trim().is_empty() {
            self.native_lang = "fa".to_string();
        }
        if self.target_lang.trim().is_empty() {
            self.target_lang = "en".to_string();
        }
        if self.hotkey.trim().is_empty() {
            self.hotkey = "Alt+Shift+Q".to_string();
        }
        if self.gemini_model.trim().is_empty() {
            self.gemini_model = "gemini-2.5-flash-lite".to_string();
        }
        if self.openai_base_url.trim().is_empty() {
            self.openai_base_url = "https://api.groq.com/openai/v1".to_string();
        }
        if self.openrouter_model.trim().is_empty() {
            self.openrouter_model = "openrouter/auto".to_string();
        }
        if !matches!(self.ui_style.as_str(), "apple" | "fluent2" | "material3") {
            self.ui_style = "apple".to_string();
        }
        if !matches!(self.ui_lang.as_str(), "fa" | "en" | "ckb" | "ku") {
            self.ui_lang = "en".to_string();
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn roundtrip_config_json() {
        let tmp = std::env::temp_dir().join(format!("werger_cfg_test_{}.json", std::process::id()));
        let mut cfg = AppConfig::default();
        cfg.native_lang = "ckb".to_string();
        cfg.target_lang = "en".to_string();
        cfg.hotkey = "Ctrl+Alt+T".to_string();
        cfg.auto_replace_when_native = true;
        cfg.provider = ProviderKind::Gemini;
        cfg.ui_style = "fluent2".to_string();
        cfg.ui_lang = "ku".to_string();

        cfg.save_to(&tmp).expect("save config");
        let loaded = AppConfig::load_from(&tmp);
        let _ = fs::remove_file(&tmp);

        assert_eq!(loaded.native_lang, "ckb");
        assert_eq!(loaded.target_lang, "en");
        assert_eq!(loaded.hotkey, "Ctrl+Alt+T");
        assert!(loaded.auto_replace_when_native);
        assert_eq!(loaded.provider, ProviderKind::Gemini);
        assert_eq!(loaded.ui_style, "fluent2");
        assert_eq!(loaded.ui_lang, "ku");
    }

    #[test]
    fn legacy_config_ignores_removed_update_endpoint() {
        let tmp = std::env::temp_dir().join(format!("werger_cfg_legacy_{}.json", std::process::id()));
        fs::write(&tmp, r#"{"update_endpoint":"https://example.com/old.json","ui_lang":"fa"}"#)
            .expect("write legacy config");
        let loaded = AppConfig::load_from(&tmp);
        let _ = fs::remove_file(&tmp);

        assert_eq!(loaded.ui_lang, "fa");
        assert!(loaded.auto_install_updates);
    }
}
