use egui::{ComboBox, DragValue, RichText, ScrollArea, Stroke, Ui, Vec2, color_picker};

use super::c32;
use crate::audio::SoundOption;
use pomodoro_core::config::{AppConfig, PRESET_MINUTES, WidgetScale, open_folder_in_os};
use pomodoro_core::i18n::{Language, Strings};
use pomodoro_core::theme::{
    ThemeFileEntry, ThemeId, ThemePalette, load_theme_file, save_theme_file, scan_theme_files,
};
use pomodoro_core::timer::TimerMode;

#[derive(Default)]
pub struct SettingsOutcome {
    pub close_settings: bool,
    pub config_changed: bool,
    pub always_on_top_changed: bool,
    pub scale_changed: bool,
    pub test_tick: bool,
    pub test_bell: bool,
    pub refresh_sounds: bool,
    pub refresh_themes: bool,
}

#[allow(clippy::too_many_arguments)]
pub fn draw_settings_view(
    ui: &mut Ui,
    rect: egui::Rect,
    config: &mut AppConfig,
    editing_mode: &mut TimerMode,
    tick_options: &[SoundOption],
    bell_options: &[SoundOption],
    theme_files: &[ThemeFileEntry],
    custom_theme_name: &mut String,
    palette: &ThemePalette,
    strings: &Strings,
) -> SettingsOutcome {
    let mut out = SettingsOutcome::default();

    ui.painter().rect(
        rect,
        28.0,
        c32(palette.body_bg),
        Stroke::new(1.5_f32, c32(palette.body_border)),
        egui::StrokeKind::Inside,
    );

    let inner = rect.shrink(16.0);
    let mut child_ui = ui.new_child(egui::UiBuilder::new().max_rect(inner));

    // Header
    child_ui.horizontal(|ui| {
        ui.label(
            RichText::new(strings.settings_title)
                .size(15.0)
                .strong()
                .color(c32(palette.body_text_primary)),
        );
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            if ui
                .add(egui::Button::new(strings.back).sense(egui::Sense::click_and_drag()))
                .clicked()
            {
                out.close_settings = true;
            }
        });
    });

    child_ui.add_space(6.0);
    child_ui.separator();
    child_ui.add_space(6.0);

    ScrollArea::vertical()
        .auto_shrink([false, false])
        .show(&mut child_ui, |ui| {
            // 1. Timer durations
            ui.label(
                RichText::new(strings.period_durations)
                    .strong()
                    .color(c32(palette.body_text_primary)),
            );
            ui.add_space(4.0);

            ui.horizontal(|ui| {
                for mode in [TimerMode::Focus, TimerMode::ShortBreak, TimerMode::LongBreak] {
                    let selected = *editing_mode == mode;
                    let label = format!(
                        "{} ({}m)",
                        strings.mode_short_label(mode),
                        minutes_for(config, mode)
                    );
                    if ui.selectable_label(selected, label).clicked() {
                        *editing_mode = mode;
                    }
                }
            });

            ui.add_space(6.0);
            let current_mins = minutes_mut(config, *editing_mode);

            ui.horizontal_wrapped(|ui| {
                ui.spacing_mut().item_spacing = Vec2::new(6.0, 6.0);
                for &preset in &PRESET_MINUTES {
                    let is_active = *current_mins == preset;
                    let btn = egui::Button::new(format!("{preset}m"))
                        .min_size(Vec2::new(58.0, 24.0))
                        .selected(is_active);
                    if ui.add(btn).clicked() {
                        *current_mins = preset;
                        out.config_changed = true;
                    }
                }
            });

            ui.add_space(6.0);
            ui.horizontal(|ui| {
                ui.label(strings.custom);
                if ui
                    .add(
                        DragValue::new(current_mins)
                            .range(1..=240)
                            .suffix(strings.min_suffix)
                            .speed(0.2),
                    )
                    .changed()
                {
                    out.config_changed = true;
                }
            });

            ui.add_space(10.0);
            ui.separator();
            ui.add_space(8.0);

            // 2. Cycles & Auto-start
            ui.label(
                RichText::new(strings.cycles_and_flow)
                    .strong()
                    .color(c32(palette.body_text_primary)),
            );
            ui.add_space(4.0);
            ui.horizontal(|ui| {
                ui.label(strings.long_break_every);
                if ui
                    .add(
                        DragValue::new(&mut config.cycles_before_long_break)
                            .range(1..=12)
                            .suffix(strings.cycles_suffix),
                    )
                    .changed()
                {
                    out.config_changed = true;
                }
            });

            if ui
                .checkbox(&mut config.auto_start_breaks, strings.auto_start_breaks)
                .changed()
            {
                out.config_changed = true;
            }
            if ui
                .checkbox(&mut config.auto_start_focus, strings.auto_start_focus)
                .changed()
            {
                out.config_changed = true;
            }
            if ui
                .checkbox(&mut config.count_skipped_focus, strings.count_skipped_focus)
                .changed()
            {
                out.config_changed = true;
            }

            ui.add_space(10.0);
            ui.separator();
            ui.add_space(8.0);

            // 3. Audio
            ui.horizontal(|ui| {
                ui.label(
                    RichText::new(strings.audio_section)
                        .strong()
                        .color(c32(palette.body_text_primary)),
                );
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    if ui
                        .small_button(strings.reload_sounds)
                        .on_hover_text(strings.reload_sounds_hint)
                        .clicked()
                    {
                        out.refresh_sounds = true;
                    }
                    if ui
                        .small_button(strings.open_folder)
                        .on_hover_text(strings.open_sounds_hint)
                        .clicked()
                    {
                        open_folder_in_os(&AppConfig::sounds_dir());
                    }
                });
            });
            ui.add_space(4.0);

            if ui.checkbox(&mut config.muted, strings.mute_all).changed() {
                out.config_changed = true;
            }

            ui.horizontal(|ui| {
                ui.label(strings.tick_tock);
                let selected_label = tick_options
                    .iter()
                    .find(|o| o.id == config.tick_sound)
                    .map(|o| o.label.as_str())
                    .unwrap_or("Custom");

                ComboBox::from_id_salt("tick_combo")
                    .selected_text(selected_label)
                    .width(150.0)
                    .show_ui(ui, |ui| {
                        for opt in tick_options {
                            if ui
                                .selectable_value(&mut config.tick_sound, opt.id.clone(), &opt.label)
                                .changed()
                            {
                                out.config_changed = true;
                            }
                        }
                    });
                if ui.small_button(strings.test).clicked() {
                    out.test_tick = true;
                }
            });

            ui.horizontal(|ui| {
                ui.label(strings.tick_volume);
                if ui
                    .add(egui::Slider::new(&mut config.tick_volume, 0.0..=1.0).show_value(false))
                    .changed()
                {
                    out.config_changed = true;
                }
            });

            ui.horizontal(|ui| {
                ui.label(strings.bell_alert);
                let selected_label = bell_options
                    .iter()
                    .find(|o| o.id == config.bell_sound)
                    .map(|o| o.label.as_str())
                    .unwrap_or("Custom");

                ComboBox::from_id_salt("bell_combo")
                    .selected_text(selected_label)
                    .width(135.0)
                    .show_ui(ui, |ui| {
                        for opt in bell_options {
                            if ui
                                .selectable_value(&mut config.bell_sound, opt.id.clone(), &opt.label)
                                .changed()
                            {
                                out.config_changed = true;
                            }
                        }
                    });
                if ui.small_button(strings.test).clicked() {
                    out.test_bell = true;
                }
            });

            ui.horizontal(|ui| {
                ui.label(strings.bell_volume);
                if ui
                    .add(egui::Slider::new(&mut config.bell_volume, 0.0..=1.0).show_value(false))
                    .changed()
                {
                    out.config_changed = true;
                }
            });

            ui.add_space(10.0);
            ui.separator();
            ui.add_space(8.0);

            // 4. Theme, Language, Scale & Behavior
            ui.horizontal(|ui| {
                ui.label(
                    RichText::new(strings.theme_and_behavior)
                        .strong()
                        .color(c32(palette.body_text_primary)),
                );
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    if ui
                        .small_button(strings.open_folder)
                        .on_hover_text(strings.open_themes_hint)
                        .clicked()
                    {
                        open_folder_in_os(&AppConfig::themes_dir());
                    }
                });
            });
            ui.add_space(4.0);

            ui.horizontal(|ui| {
                ui.label(strings.theme);
                let current_theme_text = if config.theme == ThemeId::Custom {
                    config
                        .custom_theme_file
                        .as_deref()
                        .and_then(|f| f.strip_suffix(".json"))
                        .unwrap_or(ThemeId::Custom.label())
                } else {
                    config.theme.label()
                };
                ComboBox::from_id_salt("theme_combo")
                    .selected_text(current_theme_text)
                    .width(175.0)
                    .show_ui(ui, |ui| {
                        for &theme in &ThemeId::ALL_BUILTIN {
                            let selected = config.theme == theme;
                            if ui.selectable_label(selected, theme.label()).clicked() {
                                config.theme = theme;
                                config.custom_theme_file = None;
                                out.config_changed = true;
                            }
                        }
                        ui.separator();
                        let custom_sel =
                            config.theme == ThemeId::Custom && config.custom_theme_file.is_none();
                        if ui
                            .selectable_label(custom_sel, ThemeId::Custom.label())
                            .clicked()
                        {
                            config.theme = ThemeId::Custom;
                            config.custom_theme_file = None;
                            out.config_changed = true;
                        }
                        for entry in theme_files {
                            let is_sel = config.theme == ThemeId::Custom
                                && config.custom_theme_file.as_deref()
                                    == Some(entry.file_name.as_str());
                            if ui
                                .selectable_label(is_sel, format!("JSON: {}", entry.display_name))
                                .clicked()
                                && let Some(loaded) = load_theme_file(&entry.path)
                            {
                                config.theme = ThemeId::Custom;
                                config.custom_theme_file = Some(entry.file_name.clone());
                                config.custom_theme = loaded;
                                out.config_changed = true;
                            }
                        }
                    });
            });

            if config.theme == ThemeId::Custom {
                ui.add_space(4.0);
                ui.group(|ui| {
                    ui.label(RichText::new(strings.custom_theme_editor).small().strong());
                    let mut changed = false;
                    egui::Grid::new("custom_theme_grid")
                        .num_columns(4)
                        .spacing([8.0, 4.0])
                        .show(ui, |ui| {
                            ui.label(strings.theme_body);
                            changed |= color_picker::color_edit_button_srgb(
                                ui,
                                &mut config.custom_theme.body_bg,
                            )
                            .changed();
                            ui.label(strings.theme_border);
                            changed |= color_picker::color_edit_button_srgb(
                                ui,
                                &mut config.custom_theme.body_border,
                            )
                            .changed();
                            ui.end_row();

                            ui.label(strings.theme_dial);
                            changed |= color_picker::color_edit_button_srgb(
                                ui,
                                &mut config.custom_theme.dial_bg,
                            )
                            .changed();
                            ui.label(strings.theme_ticks_off);
                            changed |= color_picker::color_edit_button_srgb(
                                ui,
                                &mut config.custom_theme.dial_tick_inactive,
                            )
                            .changed();
                            ui.end_row();

                            ui.label(strings.theme_text);
                            changed |= color_picker::color_edit_button_srgb(
                                ui,
                                &mut config.custom_theme.text_primary,
                            )
                            .changed();
                            ui.label(strings.theme_focus);
                            changed |= color_picker::color_edit_button_srgb(
                                ui,
                                &mut config.custom_theme.focus_accent,
                            )
                            .changed();
                            ui.end_row();

                            ui.label(strings.theme_short);
                            changed |= color_picker::color_edit_button_srgb(
                                ui,
                                &mut config.custom_theme.short_break_accent,
                            )
                            .changed();
                            ui.label(strings.theme_long);
                            changed |= color_picker::color_edit_button_srgb(
                                ui,
                                &mut config.custom_theme.long_break_accent,
                            )
                            .changed();
                            ui.end_row();
                        });

                    changed |= ui
                        .checkbox(
                            &mut config.custom_theme.is_light_body,
                            strings.theme_light_body,
                        )
                        .changed();
                    changed |= ui
                        .checkbox(
                            &mut config.custom_theme.is_light_dial,
                            strings.theme_light_dial,
                        )
                        .changed();

                    ui.horizontal(|ui| {
                        ui.label(strings.save_theme_as);
                        ui.add(
                            egui::TextEdit::singleline(custom_theme_name)
                                .desired_width(95.0)
                                .hint_text("meu_tema"),
                        );
                        if ui.small_button(strings.save).clicked()
                            && let Some(file_name) =
                                save_theme_file(custom_theme_name, &config.custom_theme)
                        {
                            config.custom_theme_file = Some(file_name);
                            out.refresh_themes = true;
                            out.config_changed = true;
                        }
                    });

                    if changed {
                        out.config_changed = true;
                    }
                });
            }

            ui.horizontal(|ui| {
                ui.label(strings.language);
                ComboBox::from_id_salt("lang_combo")
                    .selected_text(config.language.label())
                    .width(150.0)
                    .show_ui(ui, |ui| {
                        for &lang in &Language::ALL {
                            if ui
                                .selectable_value(&mut config.language, lang, lang.label())
                                .changed()
                            {
                                out.config_changed = true;
                            }
                        }
                    });
            });

            ui.horizontal(|ui| {
                ui.label(strings.scale);
                ComboBox::from_id_salt("scale_combo")
                    .selected_text(config.widget_scale.label(config.language))
                    .width(150.0)
                    .show_ui(ui, |ui| {
                        for &scale in &WidgetScale::ALL {
                            if ui
                                .selectable_value(
                                    &mut config.widget_scale,
                                    scale,
                                    scale.label(config.language),
                                )
                                .changed()
                            {
                                out.config_changed = true;
                                out.scale_changed = true;
                            }
                        }
                    });
            });

            if ui
                .checkbox(&mut config.visual_alert, strings.visual_alert)
                .changed()
            {
                out.config_changed = true;
            }
            if ui
                .checkbox(&mut config.keep_screen_on, strings.keep_screen_on)
                .changed()
            {
                out.config_changed = true;
            }
            if ui
                .checkbox(&mut config.always_on_top, strings.always_on_top)
                .changed()
            {
                out.config_changed = true;
                out.always_on_top_changed = true;
            }
            if ui
                .checkbox(&mut config.fade_when_unfocused, strings.fade_unfocused)
                .changed()
            {
                out.config_changed = true;
            }
            if config.fade_when_unfocused {
                ui.horizontal(|ui| {
                    ui.label(strings.inactive_opacity);
                    if ui
                        .add(
                            egui::Slider::new(&mut config.inactive_opacity, 0.25..=0.95)
                                .show_value(false),
                        )
                        .changed()
                    {
                        out.config_changed = true;
                    }
                });
            }
            if ui
                .checkbox(&mut config.compact_mode, strings.compact_mode)
                .changed()
            {
                out.config_changed = true;
            }
        });

    let _ = scan_theme_files; // kept accessible via theme module
    out
}

fn minutes_for(config: &AppConfig, mode: TimerMode) -> u32 {
    match mode {
        TimerMode::Focus => config.focus_minutes,
        TimerMode::ShortBreak => config.short_break_minutes,
        TimerMode::LongBreak => config.long_break_minutes,
    }
}

fn minutes_mut(config: &mut AppConfig, mode: TimerMode) -> &mut u32 {
    match mode {
        TimerMode::Focus => &mut config.focus_minutes,
        TimerMode::ShortBreak => &mut config.short_break_minutes,
        TimerMode::LongBreak => &mut config.long_break_minutes,
    }
}
