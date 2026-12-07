use std::fs;
use std::path::{Path, PathBuf};
#[cfg(not(target_os = "android"))]
use std::process::Command;

use directories::ProjectDirs;
use serde::{Deserialize, Serialize};

use crate::i18n::Language;
use crate::theme::{CustomThemeColors, ThemeId};

/// Pre-defined duration presets in minutes.
pub const PRESET_MINUTES: [u32; 8] = [5, 10, 15, 25, 30, 45, 60, 90];

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
pub enum WidgetScale {
    Small,
    #[default]
    Normal,
    Large,
}

impl WidgetScale {
    pub const ALL: [WidgetScale; 3] = [WidgetScale::Small, WidgetScale::Normal, WidgetScale::Large];

    pub fn factor(self) -> f32 {
        match self {
            WidgetScale::Small => 0.85,
            WidgetScale::Normal => 1.0,
            WidgetScale::Large => 1.25,
        }
    }

    pub fn label(self, lang: Language) -> &'static str {
        match (self, lang) {
            (WidgetScale::Small, Language::PtBr) => "Pequeno (85%)",
            (WidgetScale::Normal, Language::PtBr) => "Normal (100%)",
            (WidgetScale::Large, Language::PtBr) => "Grande (125%)",
            (WidgetScale::Small, Language::En) => "Small (85%)",
            (WidgetScale::Normal, Language::En) => "Normal (100%)",
            (WidgetScale::Large, Language::En) => "Large (125%)",
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct AppConfig {
    pub focus_minutes: u32,
    pub short_break_minutes: u32,
    pub long_break_minutes: u32,
    pub cycles_before_long_break: u32,
    pub count_skipped_focus: bool,
    pub auto_start_breaks: bool,
    pub auto_start_focus: bool,
    pub keep_screen_on: bool,
    pub theme: ThemeId,
    pub custom_theme_file: Option<String>,
    pub custom_theme: CustomThemeColors,
    pub language: Language,
    pub widget_scale: WidgetScale,
    pub compact_mode: bool,
    pub tick_sound: String,
    pub bell_sound: String,
    pub tick_volume: f32,
    pub bell_volume: f32,
    pub muted: bool,
    pub visual_alert: bool,
    pub always_on_top: bool,
    pub fade_when_unfocused: bool,
    pub inactive_opacity: f32,
    pub window_pos: Option<[f32; 2]>,
}

impl Default for AppConfig {
    fn default() -> Self {
        Self {
            focus_minutes: 25,
            short_break_minutes: 5,
            long_break_minutes: 15,
            cycles_before_long_break: 4,
            count_skipped_focus: false,
            auto_start_breaks: false,
            auto_start_focus: false,
            keep_screen_on: false,
            theme: ThemeId::AmberCube,
            custom_theme_file: None,
            custom_theme: CustomThemeColors::default(),
            language: Language::PtBr,
            widget_scale: WidgetScale::Normal,
            compact_mode: false,
            tick_sound: "builtin:mechanical".to_string(),
            bell_sound: "builtin:classic".to_string(),
            tick_volume: 0.65,
            bell_volume: 0.85,
            muted: false,
            visual_alert: true,
            always_on_top: cfg!(not(target_os = "linux")),
            fade_when_unfocused: cfg!(not(target_os = "linux")),
            inactive_opacity: 0.55,
            window_pos: None,
        }
    }
}

impl AppConfig {
    pub fn app_dir() -> Option<PathBuf> {
        ProjectDirs::from("io.github.gbrielgustavo", "Tiketto", "Tiketto")
            .map(|dirs| dirs.config_dir().to_path_buf())
    }

    pub fn sounds_dir() -> PathBuf {
        Self::app_dir()
            .unwrap_or_else(|| PathBuf::from("."))
            .join("sounds")
    }

    pub fn themes_dir() -> PathBuf {
        Self::app_dir()
            .unwrap_or_else(|| PathBuf::from("."))
            .join("themes")
    }

    /// Creates standard user directories for custom sounds and themes so they are easy to open.
    pub fn ensure_user_dirs() {
        let sounds = Self::sounds_dir();
        let ticks = sounds.join("ticks");
        let bells = sounds.join("bells");
        let themes = Self::themes_dir();

        let _ = fs::create_dir_all(&ticks);
        let _ = fs::create_dir_all(&bells);
        let _ = fs::create_dir_all(&themes);

        let sounds_readme = sounds.join("README.txt");
        if !sounds_readme.exists() {
            let _ = fs::write(
                sounds_readme,
                "Coloque seus arquivos de áudio (.wav, .mp3, .ogg, .flac) aqui:\n\
                 - ticks/ : sons de tic-tac do relógio (arquivos >0.8s tocam em loop)\n\
                 - bells/ : sons de alerta ao concluir cada período\n",
            );
        }

        let themes_readme = themes.join("README.txt");
        if !themes_readme.exists() {
            let _ = fs::write(
                themes_readme,
                "Temas personalizados em formato .json ficam nesta pasta.\n\
                 Você pode criar e salvar temas diretamente pelas Configurações do widget.\n",
            );
        }
    }

    pub fn config_path() -> Option<PathBuf> {
        Self::app_dir().map(|d| d.join("config.json"))
    }

    pub fn default_with_locale(locale_tag: Option<&str>) -> Self {
        let lang = match locale_tag {
            Some(tag) if tag.to_ascii_lowercase().starts_with("pt") => Language::PtBr,
            _ => Language::En,
        };
        Self {
            language: lang,
            ..Self::default()
        }
    }

    pub fn load_from_path_with_locale(path: &Path, locale_tag: Option<&str>) -> Self {
        let Ok(contents) = fs::read_to_string(path) else {
            return Self::default_with_locale(locale_tag);
        };
        serde_json::from_str(&contents).unwrap_or_else(|_| Self::default_with_locale(locale_tag))
    }

    pub fn load() -> Self {
        Self::ensure_user_dirs();
        let sys_lang = sys_locale::get_locale();
        let Some(path) = Self::config_path() else {
            return Self::default_with_locale(sys_lang.as_deref());
        };
        Self::load_from_path_with_locale(&path, sys_lang.as_deref())
    }

    pub fn save_to_path(&self, path: &Path) {
        if let Some(parent) = path.parent() {
            let _ = fs::create_dir_all(parent);
        }
        if let Ok(json) = serde_json::to_string_pretty(self) {
            let _ = fs::write(path, json);
        }
    }

    pub fn save(&self) {
        let Some(path) = Self::config_path() else {
            return;
        };
        self.save_to_path(&path);
    }
}

pub fn open_folder_in_os(path: &Path) {
    let _ = fs::create_dir_all(path);
    #[cfg(target_os = "windows")]
    {
        let _ = Command::new("explorer").arg(path).spawn();
    }
    #[cfg(target_os = "linux")]
    {
        let _ = Command::new("xdg-open").arg(path).spawn();
    }
    #[cfg(target_os = "macos")]
    {
        let _ = Command::new("open").arg(path).spawn();
    }
}
