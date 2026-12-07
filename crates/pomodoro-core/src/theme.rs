use std::fs;
use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};

use crate::config::AppConfig;
use crate::timer::TimerMode;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct Rgb(pub u8, pub u8, pub u8);

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum ThemeId {
    AmberCube,
    CrimsonArc,
    TickTime,
    ClassicTime,
    ForestOled,
    NeonRainbow,
    Custom,
}

impl ThemeId {
    pub const ALL_BUILTIN: [ThemeId; 6] = [
        ThemeId::AmberCube,
        ThemeId::CrimsonArc,
        ThemeId::TickTime,
        ThemeId::ClassicTime,
        ThemeId::ForestOled,
        ThemeId::NeonRainbow,
    ];

    pub fn label(self) -> &'static str {
        match self {
            ThemeId::AmberCube => "Amber Cube",
            ThemeId::CrimsonArc => "Crimson Arc",
            ThemeId::TickTime => "TickTime",
            ThemeId::ClassicTime => "Classic Time",
            ThemeId::ForestOled => "Forest OLED",
            ThemeId::NeonRainbow => "Neon Rainbow",
            ThemeId::Custom => "Personalizado",
        }
    }

    pub fn palette(self) -> ThemePalette {
        match self {
            ThemeId::AmberCube => ThemePalette {
                body_bg: Rgb(28, 30, 34),
                body_border: Rgb(52, 55, 62),
                body_text_primary: Rgb(245, 245, 247),
                dial_bg: Rgb(12, 13, 15),
                dial_tick_inactive: Rgb(44, 46, 52),
                text_primary: Rgb(245, 245, 247),
                text_secondary: Rgb(148, 154, 166),
                focus_accent: Rgb(235, 148, 48),
                short_break_accent: Rgb(56, 189, 148),
                long_break_accent: Rgb(86, 156, 244),
                button_bg: Rgb(40, 43, 49),
                button_hover: Rgb(58, 62, 70),
                is_light_body: false,
                is_light_dial: false,
                is_rainbow: false,
            },
            ThemeId::CrimsonArc => ThemePalette {
                body_bg: Rgb(36, 38, 43),
                body_border: Rgb(70, 74, 84),
                body_text_primary: Rgb(248, 248, 250),
                dial_bg: Rgb(14, 14, 17),
                dial_tick_inactive: Rgb(48, 46, 52),
                text_primary: Rgb(248, 248, 250),
                text_secondary: Rgb(156, 160, 170),
                focus_accent: Rgb(239, 58, 68),
                short_break_accent: Rgb(45, 212, 191),
                long_break_accent: Rgb(129, 140, 248),
                button_bg: Rgb(48, 51, 58),
                button_hover: Rgb(68, 72, 82),
                is_light_body: false,
                is_light_dial: false,
                is_rainbow: false,
            },
            ThemeId::TickTime => ThemePalette {
                body_bg: Rgb(238, 241, 246),
                body_border: Rgb(198, 206, 218),
                body_text_primary: Rgb(24, 28, 36),
                dial_bg: Rgb(15, 18, 24),
                dial_tick_inactive: Rgb(42, 48, 58),
                text_primary: Rgb(248, 250, 252),
                text_secondary: Rgb(138, 150, 168),
                focus_accent: Rgb(249, 115, 22),
                short_break_accent: Rgb(34, 211, 238),
                long_break_accent: Rgb(163, 230, 53),
                button_bg: Rgb(218, 224, 234),
                button_hover: Rgb(196, 204, 218),
                is_light_body: true,
                is_light_dial: false,
                is_rainbow: false,
            },
            ThemeId::ClassicTime => ThemePalette {
                body_bg: Rgb(30, 32, 36),
                body_border: Rgb(56, 58, 64),
                body_text_primary: Rgb(245, 245, 247),
                dial_bg: Rgb(246, 247, 249),
                dial_tick_inactive: Rgb(212, 216, 222),
                text_primary: Rgb(24, 26, 30),
                text_secondary: Rgb(100, 108, 120),
                focus_accent: Rgb(204, 24, 34),
                short_break_accent: Rgb(16, 155, 112),
                long_break_accent: Rgb(37, 99, 235),
                button_bg: Rgb(46, 49, 56),
                button_hover: Rgb(66, 70, 80),
                is_light_body: false,
                is_light_dial: true,
                is_rainbow: false,
            },
            ThemeId::ForestOled => ThemePalette {
                body_bg: Rgb(22, 28, 26),
                body_border: Rgb(44, 58, 52),
                body_text_primary: Rgb(238, 246, 242),
                dial_bg: Rgb(10, 14, 13),
                dial_tick_inactive: Rgb(36, 48, 43),
                text_primary: Rgb(238, 246, 242),
                text_secondary: Rgb(134, 158, 148),
                focus_accent: Rgb(74, 222, 128),
                short_break_accent: Rgb(56, 189, 248),
                long_break_accent: Rgb(250, 204, 21),
                button_bg: Rgb(32, 42, 38),
                button_hover: Rgb(48, 62, 56),
                is_light_body: false,
                is_light_dial: false,
                is_rainbow: false,
            },
            ThemeId::NeonRainbow => ThemePalette {
                body_bg: Rgb(18, 18, 24),
                body_border: Rgb(58, 52, 82),
                body_text_primary: Rgb(248, 248, 255),
                dial_bg: Rgb(8, 8, 12),
                dial_tick_inactive: Rgb(38, 36, 52),
                text_primary: Rgb(252, 252, 255),
                text_secondary: Rgb(152, 148, 180),
                focus_accent: Rgb(236, 72, 153),
                short_break_accent: Rgb(34, 211, 238),
                long_break_accent: Rgb(168, 85, 247),
                button_bg: Rgb(32, 30, 44),
                button_hover: Rgb(52, 48, 72),
                is_light_body: false,
                is_light_dial: false,
                is_rainbow: true,
            },
            ThemeId::Custom => CustomThemeColors::default().to_palette(),
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct CustomThemeColors {
    pub body_bg: [u8; 3],
    pub body_border: [u8; 3],
    pub dial_bg: [u8; 3],
    pub dial_tick_inactive: [u8; 3],
    pub text_primary: [u8; 3],
    pub text_secondary: [u8; 3],
    pub focus_accent: [u8; 3],
    pub short_break_accent: [u8; 3],
    pub long_break_accent: [u8; 3],
    pub is_light_body: bool,
    pub is_light_dial: bool,
}

impl Default for CustomThemeColors {
    fn default() -> Self {
        Self {
            body_bg: [28, 30, 36],
            body_border: [58, 62, 72],
            dial_bg: [12, 13, 16],
            dial_tick_inactive: [44, 46, 54],
            text_primary: [245, 245, 248],
            text_secondary: [150, 156, 168],
            focus_accent: [244, 114, 182],
            short_break_accent: [45, 212, 191],
            long_break_accent: [96, 165, 250],
            is_light_body: false,
            is_light_dial: false,
        }
    }
}

impl CustomThemeColors {
    pub fn to_palette(&self) -> ThemePalette {
        let c = |rgb: [u8; 3]| Rgb(rgb[0], rgb[1], rgb[2]);
        let body_text_primary = if self.is_light_body {
            Rgb(24, 28, 36)
        } else {
            Rgb(245, 245, 248)
        };
        let button_bg = if self.is_light_body {
            Rgb(218, 224, 234)
        } else {
            Rgb(44, 47, 55)
        };
        let button_hover = if self.is_light_body {
            Rgb(196, 204, 218)
        } else {
            Rgb(64, 68, 78)
        };
        ThemePalette {
            body_bg: c(self.body_bg),
            body_border: c(self.body_border),
            body_text_primary,
            dial_bg: c(self.dial_bg),
            dial_tick_inactive: c(self.dial_tick_inactive),
            text_primary: c(self.text_primary),
            text_secondary: c(self.text_secondary),
            focus_accent: c(self.focus_accent),
            short_break_accent: c(self.short_break_accent),
            long_break_accent: c(self.long_break_accent),
            button_bg,
            button_hover,
            is_light_body: self.is_light_body,
            is_light_dial: self.is_light_dial,
            is_rainbow: false,
        }
    }
}

#[derive(Debug, Clone)]
pub struct ThemeFileEntry {
    pub file_name: String,
    pub display_name: String,
    pub path: PathBuf,
}

pub fn theme_search_dirs() -> Vec<PathBuf> {
    let mut dirs = vec![AppConfig::themes_dir(), PathBuf::from("themes")];
    if let Ok(exe) = std::env::current_exe()
        && let Some(parent) = exe.parent()
    {
        let candidate = parent.join("themes");
        if !dirs.contains(&candidate) {
            dirs.push(candidate);
        }
    }
    dirs
}

pub fn scan_theme_files() -> Vec<ThemeFileEntry> {
    let mut entries_out = Vec::new();
    let mut seen = Vec::new();

    for dir in theme_search_dirs() {
        let Ok(entries) = fs::read_dir(&dir) else {
            continue;
        };
        for entry in entries.flatten() {
            let path = entry.path();
            if path.is_file()
                && path.extension().and_then(|e| e.to_str()) == Some("json")
                && let Some(file_name) = path.file_name().and_then(|n| n.to_str())
                && !seen.iter().any(|s| s == file_name)
            {
                seen.push(file_name.to_string());
                let stem = path
                    .file_stem()
                    .and_then(|s| s.to_str())
                    .unwrap_or(file_name);
                entries_out.push(ThemeFileEntry {
                    file_name: file_name.to_string(),
                    display_name: stem.to_string(),
                    path,
                });
            }
        }
    }
    entries_out
}

pub fn load_theme_file(path: &Path) -> Option<CustomThemeColors> {
    let content = fs::read_to_string(path).ok()?;
    serde_json::from_str(&content).ok()
}

pub fn save_theme_file(name: &str, colors: &CustomThemeColors) -> Option<String> {
    let clean: String = name
        .trim()
        .chars()
        .map(|ch| {
            if ch.is_alphanumeric() || ch == '-' || ch == '_' {
                ch
            } else {
                '_'
            }
        })
        .collect();
    if clean.is_empty() {
        return None;
    }
    let file_name = format!("{clean}.json");
    let dir = AppConfig::themes_dir();
    let _ = fs::create_dir_all(&dir);
    let path = dir.join(&file_name);
    let json = serde_json::to_string_pretty(colors).ok()?;
    fs::write(path, json).ok()?;
    Some(file_name)
}

pub fn resolve_palette(config: &AppConfig) -> ThemePalette {
    if config.theme == ThemeId::Custom {
        config.custom_theme.to_palette()
    } else {
        config.theme.palette()
    }
}

#[derive(Debug, Clone, Copy)]
pub struct ThemePalette {
    pub body_bg: Rgb,
    pub body_border: Rgb,
    pub body_text_primary: Rgb,
    pub dial_bg: Rgb,
    pub dial_tick_inactive: Rgb,
    pub text_primary: Rgb,
    pub text_secondary: Rgb,
    pub focus_accent: Rgb,
    pub short_break_accent: Rgb,
    pub long_break_accent: Rgb,
    pub button_bg: Rgb,
    pub button_hover: Rgb,
    pub is_light_body: bool,
    pub is_light_dial: bool,
    pub is_rainbow: bool,
}

impl ThemePalette {
    pub fn accent_for(&self, mode: TimerMode) -> Rgb {
        match mode {
            TimerMode::Focus => self.focus_accent,
            TimerMode::ShortBreak => self.short_break_accent,
            TimerMode::LongBreak => self.long_break_accent,
        }
    }

    pub fn rainbow_tick_color(&self, tick_index: i32, time_secs: f64) -> Rgb {
        let hue = ((tick_index as f32 / 60.0) + (time_secs as f32 * 0.18)).fract();
        let pulse = 0.56 + 0.10 * (time_secs as f32 * 3.0 + tick_index as f32 * 0.15).sin();
        hsl_to_rgb(hue, 0.95, pulse)
    }
}

fn hsl_to_rgb(h: f32, s: f32, l: f32) -> Rgb {
    let c = (1.0 - (2.0 * l - 1.0).abs()) * s;
    let x = c * (1.0 - ((h * 6.0) % 2.0 - 1.0).abs());
    let m = l - c * 0.5;
    let (r1, g1, b1) = match (h * 6.0) as i32 {
        0 => (c, x, 0.0),
        1 => (x, c, 0.0),
        2 => (0.0, c, x),
        3 => (0.0, x, c),
        4 => (x, 0.0, c),
        _ => (c, 0.0, x),
    };
    Rgb(
        ((r1 + m) * 255.0).round() as u8,
        ((g1 + m) * 255.0).round() as u8,
        ((b1 + m) * 255.0).round() as u8,
    )
}
