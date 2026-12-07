use std::f32::consts::{FRAC_PI_2, TAU};

use egui::{Align2, Color32, FontFamily, FontId, Pos2, Rect, Response, Sense, Stroke, Ui, Vec2};

use super::c32;
use pomodoro_core::config::AppConfig;
use pomodoro_core::i18n::Strings;
use pomodoro_core::theme::ThemePalette;
use pomodoro_core::timer::{TimerEngine, TimerMode, TimerStatus};

pub enum DialAction {
    None,
    ToggleRunPause,
    Reset,
    Skip,
    ToggleMute,
    ToggleAlwaysOnTop,
    ToggleCompact,
    OpenSettings,
    CloseApp,
    SelectMode(TimerMode),
}

#[allow(clippy::too_many_arguments)]
pub fn draw_dial_view(
    ui: &mut Ui,
    rect: Rect,
    engine: &TimerEngine,
    config: &AppConfig,
    palette: &ThemePalette,
    strings: &Strings,
    pulse_strength: f32,
    opacity: f32,
    is_hovered: bool,
    time_secs: f64,
) -> DialAction {
    let mut action = DialAction::None;
    let painter = &ui.painter().clone();
    let accent = c32(palette.accent_for(engine.mode));
    let fade = |c: Color32| with_opacity(c, opacity);

    // Outer squircle body
    let border_color = if pulse_strength > 0.01 {
        lerp_color(c32(palette.body_border), accent, pulse_strength * 0.85)
    } else {
        c32(palette.body_border)
    };
    let border_width = 1.5 + pulse_strength * 2.0;

    painter.rect(
        rect,
        if config.compact_mode { 28.0 } else { 36.0 },
        fade(c32(palette.body_bg)),
        Stroke::new(border_width, fade(border_color)),
        egui::StrokeKind::Inside,
    );

    if config.compact_mode {
        return draw_compact_dial(
            ui,
            rect,
            painter,
            engine,
            config,
            palette,
            strings,
            pulse_strength,
            opacity,
            is_hovered,
            time_secs,
        );
    }

    // --- Standard Mode: Larger central dial + corner vertex controls ---
    let dial_center = rect.center();
    let dial_radius = 112.0;

    if pulse_strength > 0.01 {
        painter.circle_stroke(
            dial_center,
            dial_radius + 4.0,
            Stroke::new(3.0 * pulse_strength, fade(accent.linear_multiply(0.55))),
        );
    }

    painter.circle_filled(dial_center, dial_radius, fade(c32(palette.dial_bg)));
    painter.circle_stroke(
        dial_center,
        dial_radius,
        Stroke::new(1.5_f32, fade(c32(palette.body_border))),
    );

    // 60 radial tick marks
    let remaining_frac = engine.remaining_fraction();
    let active_ticks = (remaining_frac * 60.0).ceil() as i32;
    for i in 0..60 {
        let angle = -FRAC_PI_2 + (i as f32 / 60.0) * TAU;
        let is_major = i % 5 == 0;
        let outer_r = dial_radius - 8.0;
        let inner_r = if is_major {
            dial_radius - 21.0
        } else {
            dial_radius - 16.0
        };
        let p1 = dial_center + Vec2::angled(angle) * inner_r;
        let p2 = dial_center + Vec2::angled(angle) * outer_r;

        let is_active = i < active_ticks;
        let tick_color = if is_active {
            let base = if palette.is_rainbow {
                c32(palette.rainbow_tick_color(i, time_secs))
            } else {
                accent
            };
            if pulse_strength > 0.01 {
                lerp_color(base, Color32::WHITE, pulse_strength * 0.35)
            } else {
                base
            }
        } else {
            c32(palette.dial_tick_inactive)
        };
        let width = if is_major { 2.6_f32 } else { 1.7_f32 };
        painter.line_segment([p1, p2], Stroke::new(width, fade(tick_color)));
    }

    // Mode label (clickable to switch mode)
    let mode_pos = dial_center + Vec2::new(0.0, -40.0);
    let mode_resp = ui.interact(
        Rect::from_center_size(mode_pos, Vec2::new(124.0, 20.0)),
        ui.id().with("mode_badge"),
        Sense::click_and_drag(),
    );
    let badge_color = if palette.is_rainbow {
        c32(palette.rainbow_tick_color(0, time_secs))
    } else {
        accent
    };
    painter.text(
        mode_pos,
        Align2::CENTER_CENTER,
        strings.mode_label(engine.mode),
        FontId::new(11.0, FontFamily::Proportional),
        fade(if mode_resp.hovered() {
            c32(palette.text_primary)
        } else {
            badge_color
        }),
    );
    if mode_resp.on_hover_text(strings.tip_switch_mode).clicked() {
        let next_mode = match engine.mode {
            TimerMode::Focus => TimerMode::ShortBreak,
            TimerMode::ShortBreak => TimerMode::LongBreak,
            TimerMode::LongBreak => TimerMode::Focus,
        };
        action = DialAction::SelectMode(next_mode);
    }

    // Digital MM:SS readout
    painter.text(
        dial_center + Vec2::new(0.0, -2.0),
        Align2::CENTER_CENTER,
        engine.remaining_formatted(),
        FontId::new(42.0, FontFamily::Monospace),
        fade(c32(palette.text_primary)),
    );

    // Waiting indicator or cycle dots
    if engine.status == TimerStatus::WaitingNext {
        painter.text(
            dial_center + Vec2::new(0.0, 34.0),
            Align2::CENTER_CENTER,
            strings.ready_start,
            FontId::new(10.0, FontFamily::Proportional),
            fade(accent),
        );
    } else {
        draw_cycle_dots(
            painter,
            dial_center + Vec2::new(0.0, 34.0),
            engine.mode,
            engine.completed_focus_cycles,
            config.cycles_before_long_break.max(1),
            fade(accent),
            fade(c32(palette.text_secondary)),
        );
    }

    // Cycle counter text
    painter.text(
        dial_center + Vec2::new(0.0, 52.0),
        Align2::CENTER_CENTER,
        format!("{}: {}", strings.cycles, engine.completed_focus_cycles),
        FontId::new(10.5, FontFamily::Proportional),
        fade(c32(palette.text_secondary)),
    );

    // --- 4 Corner Vertex Controls ---
    let top_y = rect.top() + 22.0;
    let bot_y = rect.bottom() - 24.0;

    // Top-Left: Pin (Always on Top) & Compact Mode
    let pin_center = Pos2::new(rect.left() + 22.0, top_y);
    let pin_resp = icon_hit_area(ui, "pin_btn", pin_center, 22.0);
    draw_pin_icon(
        painter,
        pin_center,
        config.always_on_top,
        pin_resp.hovered(),
        accent,
        palette,
        opacity,
    );
    if pin_resp
        .on_hover_text(if config.always_on_top {
            strings.tip_pin_on
        } else {
            strings.tip_pin_off
        })
        .clicked()
    {
        action = DialAction::ToggleAlwaysOnTop;
    }

    let compact_center = Pos2::new(rect.left() + 46.0, top_y);
    let compact_resp = icon_hit_area(ui, "compact_btn", compact_center, 22.0);
    draw_compact_icon(
        painter,
        compact_center,
        compact_resp.hovered(),
        palette,
        opacity,
    );
    if compact_resp.on_hover_text(strings.tip_compact).clicked() {
        action = DialAction::ToggleCompact;
    }

    // Top-Right: Settings & Close
    let close_center = Pos2::new(rect.right() - 22.0, top_y);
    let close_resp = icon_hit_area(ui, "close_btn", close_center, 22.0);
    draw_close_icon(painter, close_center, close_resp.hovered(), palette, opacity);
    if close_resp.on_hover_text(strings.tip_close).clicked() {
        action = DialAction::CloseApp;
    }

    let gear_center = Pos2::new(rect.right() - 46.0, top_y);
    let gear_resp = icon_hit_area(ui, "gear_btn", gear_center, 22.0);
    draw_gear_icon(painter, gear_center, gear_resp.hovered(), palette, opacity);
    if gear_resp.on_hover_text(strings.tip_settings).clicked() {
        action = DialAction::OpenSettings;
    }

    // Bottom-Left: Mute & Reset
    let mute_pos = Pos2::new(rect.left() + 24.0, bot_y);
    let mute_resp = circle_btn_hit(ui, "mute_btn", mute_pos, 14.0);
    painter.circle_filled(
        mute_pos,
        14.0,
        fade(if mute_resp.hovered() {
            c32(palette.button_hover)
        } else {
            c32(palette.button_bg)
        }),
    );
    draw_speaker_icon(painter, mute_pos, config.muted, palette, accent, opacity);
    if mute_resp
        .on_hover_text(if config.muted {
            strings.tip_unmute
        } else {
            strings.tip_mute
        })
        .clicked()
    {
        action = DialAction::ToggleMute;
    }

    let reset_pos = Pos2::new(rect.left() + 56.0, bot_y);
    let reset_resp = circle_btn_hit(ui, "reset_btn", reset_pos, 14.0);
    painter.circle_filled(
        reset_pos,
        14.0,
        fade(if reset_resp.hovered() {
            c32(palette.button_hover)
        } else {
            c32(palette.button_bg)
        }),
    );
    draw_reset_icon(painter, reset_pos, palette, opacity);
    if reset_resp.on_hover_text(strings.tip_reset).clicked() {
        action = DialAction::Reset;
    }

    // Bottom-Right: Skip & Play/Pause
    let skip_pos = Pos2::new(rect.right() - 62.0, bot_y);
    let skip_resp = circle_btn_hit(ui, "skip_btn", skip_pos, 14.0);
    painter.circle_filled(
        skip_pos,
        14.0,
        fade(if skip_resp.hovered() {
            c32(palette.button_hover)
        } else {
            c32(palette.button_bg)
        }),
    );
    draw_skip_icon(painter, skip_pos, palette, opacity);
    if skip_resp.on_hover_text(strings.tip_skip).clicked() {
        action = DialAction::Skip;
    }

    let play_pos = Pos2::new(rect.right() - 26.0, bot_y - 2.0);
    let play_resp = circle_btn_hit(ui, "play_btn", play_pos, 18.0);
    let play_bg = if play_resp.hovered() {
        lerp_color(accent, Color32::WHITE, 0.18)
    } else {
        accent
    };
    painter.circle_filled(play_pos, 18.0, fade(play_bg));
    let icon_fg = if palette.is_light_dial {
        Color32::WHITE
    } else {
        Color32::from_rgb(14, 15, 18)
    };
    if engine.status == TimerStatus::Running {
        draw_pause_icon(painter, play_pos, fade(icon_fg));
    } else {
        draw_play_icon(painter, play_pos, fade(icon_fg));
    }
    if play_resp
        .on_hover_text(if engine.status == TimerStatus::Running {
            strings.tip_pause
        } else {
            strings.tip_start
        })
        .clicked()
    {
        action = DialAction::ToggleRunPause;
    }

    action
}

#[allow(clippy::too_many_arguments)]
fn draw_compact_dial(
    ui: &mut Ui,
    rect: Rect,
    painter: &egui::Painter,
    engine: &TimerEngine,
    _config: &AppConfig,
    palette: &ThemePalette,
    strings: &Strings,
    pulse_strength: f32,
    opacity: f32,
    is_hovered: bool,
    time_secs: f64,
) -> DialAction {
    let mut action = DialAction::None;
    let accent = c32(palette.accent_for(engine.mode));
    let fade = |c: Color32| with_opacity(c, opacity);
    let dial_center = rect.center();
    let dial_radius = (rect.width().min(rect.height()) * 0.5) - 10.0;

    painter.circle_filled(dial_center, dial_radius, fade(c32(palette.dial_bg)));
    painter.circle_stroke(
        dial_center,
        dial_radius,
        Stroke::new(1.5_f32, fade(c32(palette.body_border))),
    );

    let remaining_frac = engine.remaining_fraction();
    let active_ticks = (remaining_frac * 60.0).ceil() as i32;
    for i in 0..60 {
        let angle = -FRAC_PI_2 + (i as f32 / 60.0) * TAU;
        let is_major = i % 5 == 0;
        let outer_r = dial_radius - 6.0;
        let inner_r = if is_major {
            dial_radius - 17.0
        } else {
            dial_radius - 13.0
        };
        let p1 = dial_center + Vec2::angled(angle) * inner_r;
        let p2 = dial_center + Vec2::angled(angle) * outer_r;

        let tick_color = if i < active_ticks {
            let base = if palette.is_rainbow {
                c32(palette.rainbow_tick_color(i, time_secs))
            } else {
                accent
            };
            if pulse_strength > 0.01 {
                lerp_color(base, Color32::WHITE, pulse_strength * 0.35)
            } else {
                base
            }
        } else {
            c32(palette.dial_tick_inactive)
        };
        painter.line_segment(
            [p1, p2],
            Stroke::new(if is_major { 2.3_f32 } else { 1.5_f32 }, fade(tick_color)),
        );
    }

    // Time readout
    painter.text(
        dial_center + Vec2::new(0.0, if is_hovered { -10.0 } else { 0.0 }),
        Align2::CENTER_CENTER,
        engine.remaining_formatted(),
        FontId::new(34.0, FontFamily::Monospace),
        fade(c32(palette.text_primary)),
    );

    // Double click anywhere in compact dial to expand
    let dial_resp = ui.interact(
        Rect::from_center_size(dial_center, Vec2::splat(dial_radius * 1.4)),
        ui.id().with("compact_dbl"),
        Sense::click_and_drag(),
    );
    if dial_resp.double_clicked() {
        action = DialAction::ToggleCompact;
    }

    // Hover-only controls in compact mode
    if is_hovered {
        let expand_pos = Pos2::new(rect.right() - 18.0, rect.top() + 18.0);
        let expand_resp = icon_hit_area(ui, "expand_btn", expand_pos, 20.0);
        draw_expand_icon(painter, expand_pos, expand_resp.hovered(), palette, opacity);
        if expand_resp.on_hover_text(strings.tip_expand).clicked() {
            action = DialAction::ToggleCompact;
        }

        let play_pos = dial_center + Vec2::new(0.0, 28.0);
        let play_resp = circle_btn_hit(ui, "compact_play", play_pos, 15.0);
        painter.circle_filled(play_pos, 15.0, accent);
        let icon_fg = if palette.is_light_dial {
            Color32::WHITE
        } else {
            Color32::from_rgb(14, 15, 18)
        };
        if engine.status == TimerStatus::Running {
            draw_pause_icon(painter, play_pos, icon_fg);
        } else {
            draw_play_icon(painter, play_pos, icon_fg);
        }
        if play_resp
            .on_hover_text(if engine.status == TimerStatus::Running {
                strings.tip_pause
            } else {
                strings.tip_start
            })
            .clicked()
        {
            action = DialAction::ToggleRunPause;
        }
    }

    action
}

fn draw_cycle_dots(
    painter: &egui::Painter,
    center: Pos2,
    mode: TimerMode,
    completed: u32,
    interval: u32,
    accent: Color32,
    inactive: Color32,
) {
    let count = interval.clamp(1, 8);
    let filled_in_set = if mode == TimerMode::LongBreak {
        count
    } else {
        completed % count
    };
    let spacing = 10.0;
    let total_w = (count.saturating_sub(1) as f32) * spacing;
    let start_x = center.x - total_w * 0.5;
    for i in 0..count {
        let p = Pos2::new(start_x + (i as f32) * spacing, center.y);
        if i < filled_in_set {
            painter.circle_filled(p, 3.0, accent);
        } else {
            painter.circle_stroke(p, 2.7, Stroke::new(1.1_f32, inactive));
        }
    }
}

fn icon_hit_area(ui: &mut Ui, id: &str, center: Pos2, size: f32) -> Response {
    ui.interact(
        Rect::from_center_size(center, Vec2::splat(size)),
        ui.id().with(id),
        Sense::click_and_drag(),
    )
}

fn circle_btn_hit(ui: &mut Ui, id: &str, center: Pos2, radius: f32) -> Response {
    ui.interact(
        Rect::from_center_size(center, Vec2::splat(radius * 2.0)),
        ui.id().with(id),
        Sense::click_and_drag(),
    )
}

fn draw_play_icon(painter: &egui::Painter, c: Pos2, color: Color32) {
    let pts = vec![
        Pos2::new(c.x - 3.5, c.y - 5.5),
        Pos2::new(c.x + 6.0, c.y),
        Pos2::new(c.x - 3.5, c.y + 5.5),
    ];
    painter.add(egui::Shape::convex_polygon(pts, color, Stroke::NONE));
}

fn draw_pause_icon(painter: &egui::Painter, c: Pos2, color: Color32) {
    painter.rect_filled(
        Rect::from_center_size(Pos2::new(c.x - 3.2, c.y), Vec2::new(3.2, 10.5)),
        1.0,
        color,
    );
    painter.rect_filled(
        Rect::from_center_size(Pos2::new(c.x + 3.2, c.y), Vec2::new(3.2, 10.5)),
        1.0,
        color,
    );
}

fn draw_reset_icon(painter: &egui::Painter, c: Pos2, palette: &ThemePalette, opacity: f32) {
    let color = with_opacity(c32(palette.body_text_primary), opacity);
    let r = 5.2;
    let mut pts = Vec::new();
    for i in 0..=16 {
        let a = -0.3 + (i as f32 / 16.0) * (TAU * 0.78);
        pts.push(c + Vec2::angled(a) * r);
    }
    painter.add(egui::Shape::line(pts, Stroke::new(1.5_f32, color)));
    let tip = c + Vec2::new(r * 0.9, -1.6);
    painter.line_segment([tip, tip + Vec2::new(-3.2, -1.4)], Stroke::new(1.4_f32, color));
    painter.line_segment([tip, tip + Vec2::new(-1.0, -3.8)], Stroke::new(1.4_f32, color));
}

fn draw_skip_icon(painter: &egui::Painter, c: Pos2, palette: &ThemePalette, opacity: f32) {
    let color = with_opacity(c32(palette.body_text_primary), opacity);
    let pts = vec![
        Pos2::new(c.x - 4.2, c.y - 4.2),
        Pos2::new(c.x + 2.0, c.y),
        Pos2::new(c.x - 4.2, c.y + 4.2),
    ];
    painter.add(egui::Shape::convex_polygon(pts, color, Stroke::NONE));
    painter.line_segment(
        [
            Pos2::new(c.x + 3.6, c.y - 4.2),
            Pos2::new(c.x + 3.6, c.y + 4.2),
        ],
        Stroke::new(1.7_f32, color),
    );
}

fn draw_speaker_icon(
    painter: &egui::Painter,
    c: Pos2,
    muted: bool,
    palette: &ThemePalette,
    accent: Color32,
    opacity: f32,
) {
    let color = with_opacity(
        if muted {
            Color32::from_rgb(239, 68, 68)
        } else {
            c32(palette.body_text_primary)
        },
        opacity,
    );
    let body = vec![
        Pos2::new(c.x - 5.0, c.y - 2.2),
        Pos2::new(c.x - 2.2, c.y - 2.2),
        Pos2::new(c.x + 1.4, c.y - 5.0),
        Pos2::new(c.x + 1.4, c.y + 5.0),
        Pos2::new(c.x - 2.2, c.y + 2.2),
        Pos2::new(c.x - 5.0, c.y + 2.2),
    ];
    painter.add(egui::Shape::convex_polygon(body, color, Stroke::NONE));

    if muted {
        painter.line_segment(
            [
                Pos2::new(c.x + 3.2, c.y - 2.8),
                Pos2::new(c.x + 6.8, c.y + 2.8),
            ],
            Stroke::new(1.5_f32, color),
        );
        painter.line_segment(
            [
                Pos2::new(c.x + 6.8, c.y - 2.8),
                Pos2::new(c.x + 3.2, c.y + 2.8),
            ],
            Stroke::new(1.5_f32, color),
        );
    } else {
        let wave = with_opacity(accent, opacity);
        painter.line_segment(
            [
                Pos2::new(c.x + 3.6, c.y - 2.2),
                Pos2::new(c.x + 3.6, c.y + 2.2),
            ],
            Stroke::new(1.4_f32, wave),
        );
        painter.line_segment(
            [
                Pos2::new(c.x + 6.0, c.y - 3.8),
                Pos2::new(c.x + 6.0, c.y + 3.8),
            ],
            Stroke::new(1.4_f32, wave),
        );
    }
}

fn draw_pin_icon(
    painter: &egui::Painter,
    c: Pos2,
    active: bool,
    hovered: bool,
    accent: Color32,
    palette: &ThemePalette,
    opacity: f32,
) {
    let color = with_opacity(
        if active {
            accent
        } else if hovered {
            c32(palette.body_text_primary)
        } else {
            c32(palette.text_secondary)
        },
        opacity,
    );
    if active {
        painter.circle_filled(c, 3.8, color);
        painter.circle_stroke(c, 6.4, Stroke::new(1.2_f32, color));
    } else {
        painter.circle_stroke(c, 4.2, Stroke::new(1.4_f32, color));
    }
}

fn draw_compact_icon(
    painter: &egui::Painter,
    c: Pos2,
    hovered: bool,
    palette: &ThemePalette,
    opacity: f32,
) {
    let color = with_opacity(
        if hovered {
            c32(palette.body_text_primary)
        } else {
            c32(palette.text_secondary)
        },
        opacity,
    );
    painter.rect_stroke(
        Rect::from_center_size(c, Vec2::splat(10.0)),
        2.0,
        Stroke::new(1.3_f32, color),
        egui::StrokeKind::Inside,
    );
    painter.rect_filled(
        Rect::from_center_size(c, Vec2::splat(4.0)),
        1.0,
        color,
    );
}

fn draw_expand_icon(
    painter: &egui::Painter,
    c: Pos2,
    hovered: bool,
    palette: &ThemePalette,
    opacity: f32,
) {
    let color = with_opacity(
        if hovered {
            c32(palette.text_primary)
        } else {
            c32(palette.text_secondary)
        },
        opacity,
    );
    painter.rect_stroke(
        Rect::from_center_size(c, Vec2::splat(10.0)),
        2.0,
        Stroke::new(1.4_f32, color),
        egui::StrokeKind::Inside,
    );
}

fn draw_gear_icon(
    painter: &egui::Painter,
    c: Pos2,
    hovered: bool,
    palette: &ThemePalette,
    opacity: f32,
) {
    let color = with_opacity(
        if hovered {
            c32(palette.body_text_primary)
        } else {
            c32(palette.text_secondary)
        },
        opacity,
    );
    painter.circle_stroke(c, 3.8, Stroke::new(1.5_f32, color));
    for i in 0..6 {
        let a = (i as f32 / 6.0) * TAU;
        let p1 = c + Vec2::angled(a) * 4.2;
        let p2 = c + Vec2::angled(a) * 6.2;
        painter.line_segment([p1, p2], Stroke::new(1.5_f32, color));
    }
}

fn draw_close_icon(
    painter: &egui::Painter,
    c: Pos2,
    hovered: bool,
    palette: &ThemePalette,
    opacity: f32,
) {
    let color = with_opacity(
        if hovered {
            Color32::from_rgb(239, 68, 68)
        } else {
            c32(palette.text_secondary)
        },
        opacity,
    );
    let d = 4.0;
    painter.line_segment(
        [Pos2::new(c.x - d, c.y - d), Pos2::new(c.x + d, c.y + d)],
        Stroke::new(1.5_f32, color),
    );
    painter.line_segment(
        [Pos2::new(c.x + d, c.y - d), Pos2::new(c.x - d, c.y + d)],
        Stroke::new(1.5_f32, color),
    );
}

fn with_opacity(c: Color32, opacity: f32) -> Color32 {
    let a = ((c.a() as f32) * opacity.clamp(0.15, 1.0)).round() as u8;
    Color32::from_rgba_unmultiplied(c.r(), c.g(), c.b(), a)
}

fn lerp_color(a: Color32, b: Color32, t: f32) -> Color32 {
    let t = t.clamp(0.0, 1.0);
    let mix = |x: u8, y: u8| -> u8 { (x as f32 + (y as f32 - x as f32) * t).round() as u8 };
    Color32::from_rgba_unmultiplied(mix(a.r(), b.r()), mix(a.g(), b.g()), mix(a.b(), b.b()), a.a())
}
