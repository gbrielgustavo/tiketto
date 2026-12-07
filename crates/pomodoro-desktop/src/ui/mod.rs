mod dial;
mod settings;

use std::sync::{Arc, Condvar, Mutex};
use std::thread::{self, JoinHandle};
use std::time::{Duration, Instant};

use eframe::egui;
#[cfg(target_os = "windows")]
use egui::Pos2;
use egui::{Color32, Sense, Vec2, ViewportCommand, WindowLevel};

use crate::audio::{AudioManager, SoundOption};
use pomodoro_core::config::AppConfig;
use pomodoro_core::i18n::Strings;
use pomodoro_core::theme::{Rgb, ThemeFileEntry, resolve_palette, scan_theme_files};
use pomodoro_core::timer::{TimerEngine, TimerMode, TimerStatus};

pub fn c32(rgb: Rgb) -> Color32 {
    Color32::from_rgb(rgb.0, rgb.1, rgb.2)
}

pub const WIDGET_SIZE: Vec2 = Vec2::new(296.0, 296.0);
pub const COMPACT_SIZE: Vec2 = Vec2::new(216.0, 216.0);
pub const SETTINGS_SIZE: Vec2 = Vec2::new(340.0, 480.0);

struct SharedData {
    config: AppConfig,
    timer: TimerEngine,
    alert_until: Option<Instant>,
    tick_options: Vec<SoundOption>,
    bell_options: Vec<SoundOption>,
    refresh_sounds: bool,
    test_tick: bool,
    test_bell: bool,
    stop_thread: bool,
}

pub struct PomodoroApp {
    shared: Arc<(Mutex<SharedData>, Condvar)>,
    worker: Option<JoinHandle<()>>,
    theme_files: Vec<ThemeFileEntry>,
    custom_theme_name: String,
    show_settings: bool,
    editing_mode: TimerMode,
    last_saved_pos: Option<[f32; 2]>,
    last_target_size: Option<Vec2>,
    native_ppp: Option<f32>,
    #[cfg(target_os = "windows")]
    drag_grab_offset: Option<Pos2>,
    keep_awake: KeepAwakeGuard,
}

impl PomodoroApp {
    pub fn new(config: AppConfig) -> Self {
        let timer = TimerEngine::new(&config);
        let theme_files = scan_theme_files();
        let last_saved_pos = config.window_pos;

        let shared = Arc::new((
            Mutex::new(SharedData {
                config,
                timer,
                alert_until: None,
                tick_options: Vec::new(),
                bell_options: Vec::new(),
                refresh_sounds: false,
                test_tick: false,
                test_bell: false,
                stop_thread: false,
            }),
            Condvar::new(),
        ));

        let worker_shared = Arc::clone(&shared);
        let worker = thread::spawn(move || run_audio_timer_thread(worker_shared));

        Self {
            shared,
            worker: Some(worker),
            theme_files,
            custom_theme_name: "meu_tema".to_string(),
            show_settings: false,
            editing_mode: TimerMode::Focus,
            last_saved_pos,
            last_target_size: None,
            native_ppp: None,
            #[cfg(target_os = "windows")]
            drag_grab_offset: None,
            keep_awake: KeepAwakeGuard::default(),
        }
    }

    pub fn initial_size(config: &AppConfig) -> Vec2 {
        let base = if config.compact_mode {
            COMPACT_SIZE
        } else {
            WIDGET_SIZE
        };
        base * config.widget_scale.factor()
    }

    fn desired_size(&self, config: &AppConfig) -> Vec2 {
        let base = if self.show_settings {
            SETTINGS_SIZE
        } else if config.compact_mode {
            COMPACT_SIZE
        } else {
            WIDGET_SIZE
        };
        base * config.widget_scale.factor()
    }

    fn sync_viewport_size_and_scale(&mut self, ctx: &egui::Context, config: &AppConfig) {
        if self.native_ppp.is_none() {
            self.native_ppp = Some(ctx.pixels_per_point());
        }
        if let Some(base_ppp) = self.native_ppp {
            let target_ppp = base_ppp * config.widget_scale.factor();
            if (ctx.pixels_per_point() - target_ppp).abs() > 0.01 {
                ctx.set_pixels_per_point(target_ppp);
            }
        }
        let target = self.desired_size(config);
        if self.last_target_size != Some(target) {
            self.last_target_size = Some(target);
            ctx.send_viewport_cmd(ViewportCommand::InnerSize(target));
        }
    }

    fn apply_window_level(ctx: &egui::Context, always_on_top: bool) {
        let level = if always_on_top {
            WindowLevel::AlwaysOnTop
        } else {
            WindowLevel::Normal
        };
        ctx.send_viewport_cmd(ViewportCommand::WindowLevel(level));
    }
}

fn run_audio_timer_thread(shared: Arc<(Mutex<SharedData>, Condvar)>) {
    let mut audio = AudioManager::new();
    {
        let (lock, _) = &*shared;
        let mut data = lock.lock().unwrap();
        data.tick_options = audio.tick_options.clone();
        data.bell_options = audio.bell_options.clone();
    }

    let (lock, cvar) = &*shared;
    loop {
        let mut data = lock.lock().unwrap();
        if data.stop_thread {
            audio.stop_loop();
            break;
        }

        if data.refresh_sounds {
            data.refresh_sounds = false;
            audio.refresh_sounds();
            data.tick_options = audio.tick_options.clone();
            data.bell_options = audio.bell_options.clone();
        }
        if data.test_tick {
            data.test_tick = false;
            audio.play_tick_preview(&data.config.tick_sound, true, data.config.tick_volume);
        }
        if data.test_bell {
            data.test_bell = false;
            audio.play_bell(&data.config.bell_sound, data.config.bell_volume, false);
        }

        let now = Instant::now();
        let data_ref = &mut *data;
        let tick = data_ref.timer.update(now, &data_ref.config);

        audio.sync_loop(
            data.timer.status == TimerStatus::Running,
            &data.config.tick_sound,
            data.config.tick_volume,
            data.config.muted,
        );

        if tick.second_changed {
            audio.play_tick(
                &data.config.tick_sound,
                tick.is_even_second,
                data.config.tick_volume,
                data.config.muted,
            );
        }
        if tick.period_completed.is_some() {
            audio.play_bell(
                &data.config.bell_sound,
                data.config.bell_volume,
                data.config.muted,
            );
            if data.config.visual_alert {
                data.alert_until = Some(now + Duration::from_secs(5));
            }
        }

        if data.timer.status == TimerStatus::Running {
            drop(cvar.wait_timeout(data, Duration::from_millis(40)));
        } else {
            drop(cvar.wait(data));
        }
    }
}

fn current_pulse_strength(
    config: &AppConfig,
    alert_until: Option<Instant>,
    now: Instant,
) -> f32 {
    if !config.visual_alert {
        return 0.0;
    }
    if let Some(until) = alert_until
        && now < until
    {
        let secs = (until - now).as_secs_f32();
        return (secs * 5.0).sin().abs();
    }
    0.0
}

impl eframe::App for PomodoroApp {
    fn clear_color(&self, _visuals: &egui::Visuals) -> [f32; 4] {
        [0.0, 0.0, 0.0, 0.0]
    }

    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        let now = Instant::now();
        let (config_snapshot, keep_on, is_running, next_sec_ms, is_rainbow, pulse) = {
            let (lock, _) = &*self.shared;
            let mut data = lock.lock().unwrap();

            // Persist window position when moved
            if let Some(outer_rect) = ctx.input(|i| i.viewport().outer_rect) {
                let pos = [outer_rect.min.x, outer_rect.min.y];
                if self.last_saved_pos != Some(pos) {
                    self.last_saved_pos = Some(pos);
                    data.config.window_pos = Some(pos);
                }
            }

            let palette = resolve_palette(&data.config);
            let p = current_pulse_strength(&data.config, data.alert_until, now);
            (
                data.config.clone(),
                data.config.keep_screen_on,
                data.timer.status == TimerStatus::Running,
                data.timer.ms_until_next_second(),
                palette.is_rainbow,
                p,
            )
        };

        self.sync_viewport_size_and_scale(ctx, &config_snapshot);
        self.keep_awake.set_active(keep_on);

        let palette = resolve_palette(&config_snapshot);
        let strings = Strings::for_lang(config_snapshot.language);

        let mut visuals = if palette.is_light_body && self.show_settings {
            let mut v = egui::Visuals::light();
            v.window_fill = Color32::from_rgb(245, 247, 250);
            v.widgets.noninteractive.bg_fill = Color32::from_rgb(245, 247, 250);
            v
        } else {
            let mut v = egui::Visuals::dark();
            v.window_fill = Color32::from_rgb(30, 32, 38);
            v.widgets.noninteractive.bg_fill = Color32::from_rgb(30, 32, 38);
            v
        };
        visuals.panel_fill = Color32::TRANSPARENT;
        ctx.set_visuals(visuals);

        let is_hovered = ctx.input(|i| i.pointer.hover_pos().is_some() || i.pointer.any_down());
        let target_opacity = if !self.show_settings
            && config_snapshot.always_on_top
            && config_snapshot.fade_when_unfocused
            && !is_hovered
        {
            config_snapshot.inactive_opacity
        } else {
            1.0
        };
        let opacity = ctx.animate_value_with_time(
            egui::Id::new("widget_opacity"),
            target_opacity,
            0.18,
        );
        let animating_opacity = (opacity - target_opacity).abs() > 0.005;

        let time_secs = ctx.input(|i| i.time);

        let mut need_size_sync = false;
        let mut need_repaint = false;
        let mut updated_always_on_top: Option<bool> = None;
        let mut close_app = false;

        egui::CentralPanel::default()
            .frame(egui::Frame::NONE)
            .show(ctx, |ui| {
                let rect = ui.max_rect();

                let bg_resp = ui.interact(rect, ui.id().with("widget_drag"), Sense::drag());
                #[cfg(target_os = "windows")]
                {
                    if bg_resp.drag_started() {
                        self.drag_grab_offset = ctx.input(|i| i.pointer.interact_pos());
                    }
                    if bg_resp.dragged() {
                        if let (Some(grab), Some(pointer), Some(outer)) = (
                            self.drag_grab_offset,
                            ctx.input(|i| i.pointer.interact_pos()),
                            ctx.input(|i| i.viewport().outer_rect),
                        ) {
                            let delta = pointer - grab;
                            if delta.length_sq() > 0.25 {
                                ctx.send_viewport_cmd(ViewportCommand::OuterPosition(
                                    outer.min + delta,
                                ));
                            }
                        }
                    } else if bg_resp.drag_stopped() {
                        self.drag_grab_offset = None;
                    }
                }
                #[cfg(not(target_os = "windows"))]
                {
                    if bg_resp.hovered() && bg_resp.drag_started() {
                        ctx.send_viewport_cmd(ViewportCommand::StartDrag);
                    }
                }

                let (lock, cvar) = &*self.shared;
                let mut data = lock.lock().unwrap();
                let data_ref = &mut *data;

                if self.show_settings {
                    let out = settings::draw_settings_view(
                        ui,
                        rect,
                        &mut data_ref.config,
                        &mut self.editing_mode,
                        &data_ref.tick_options,
                        &data_ref.bell_options,
                        &self.theme_files,
                        &mut self.custom_theme_name,
                        &palette,
                        strings,
                    );
                    if out.config_changed {
                        data_ref.timer.apply_config_durations(&data_ref.config);
                        data_ref.config.save();
                        cvar.notify_one();
                    }
                    if out.always_on_top_changed {
                        updated_always_on_top = Some(data_ref.config.always_on_top);
                    }
                    if out.refresh_sounds {
                        data_ref.refresh_sounds = true;
                        cvar.notify_one();
                    }
                    if out.refresh_themes {
                        self.theme_files = scan_theme_files();
                    }
                    if out.test_tick {
                        data_ref.test_tick = true;
                        cvar.notify_one();
                    }
                    if out.test_bell {
                        data_ref.test_bell = true;
                        cvar.notify_one();
                    }
                    if out.close_settings {
                        self.show_settings = false;
                        need_size_sync = true;
                        need_repaint = true;
                    }
                    if out.scale_changed {
                        need_size_sync = true;
                        need_repaint = true;
                    }
                } else {
                    match dial::draw_dial_view(
                        ui,
                        rect,
                        &data_ref.timer,
                        &data_ref.config,
                        &palette,
                        strings,
                        pulse,
                        opacity,
                        is_hovered,
                        time_secs,
                    ) {
                        dial::DialAction::None => {}
                        dial::DialAction::ToggleRunPause => {
                            data_ref.alert_until = None;
                            data_ref.timer.toggle_run_pause(now);
                            cvar.notify_one();
                            need_repaint = true;
                        }
                        dial::DialAction::Reset => {
                            data_ref.alert_until = None;
                            data_ref.timer.reset_or_clear_cycles(&data_ref.config);
                            cvar.notify_one();
                            need_repaint = true;
                        }
                        dial::DialAction::Skip => {
                            data_ref.alert_until = None;
                            data_ref.timer.skip_period(&data_ref.config, now);
                            cvar.notify_one();
                            need_repaint = true;
                        }
                        dial::DialAction::ToggleMute => {
                            data_ref.config.muted = !data_ref.config.muted;
                            data_ref.config.save();
                            cvar.notify_one();
                        }
                        dial::DialAction::ToggleAlwaysOnTop => {
                            data_ref.config.always_on_top = !data_ref.config.always_on_top;
                            updated_always_on_top = Some(data_ref.config.always_on_top);
                            data_ref.config.save();
                        }
                        dial::DialAction::ToggleCompact => {
                            data_ref.config.compact_mode = !data_ref.config.compact_mode;
                            data_ref.config.save();
                            need_size_sync = true;
                            need_repaint = true;
                        }
                        dial::DialAction::OpenSettings => {
                            self.show_settings = true;
                            need_size_sync = true;
                            need_repaint = true;
                        }
                        dial::DialAction::CloseApp => {
                            data_ref.stop_thread = true;
                            data_ref.config.save();
                            cvar.notify_one();
                            close_app = true;
                        }
                        dial::DialAction::SelectMode(mode) => {
                            data_ref.alert_until = None;
                            data_ref.timer.select_mode(mode, &data_ref.config);
                            cvar.notify_one();
                            need_repaint = true;
                        }
                    }
                }
            });

        if let Some(aot) = updated_always_on_top {
            Self::apply_window_level(ctx, aot);
        }
        if need_size_sync {
            let (lock, _) = &*self.shared;
            let cfg = lock.lock().unwrap().config.clone();
            self.sync_viewport_size_and_scale(ctx, &cfg);
        }
        if close_app {
            ctx.send_viewport_cmd(ViewportCommand::Close);
            return;
        }
        if need_repaint {
            ctx.request_repaint();
        } else if animating_opacity {
            ctx.request_repaint_after(Duration::from_millis(16));
        } else if pulse > 0.01 {
            ctx.request_repaint_after(Duration::from_millis(60));
        } else if is_running && is_rainbow && !self.show_settings {
            ctx.request_repaint_after(Duration::from_millis(120));
        } else if is_running {
            ctx.request_repaint_after(Duration::from_millis(next_sec_ms.clamp(20, 1000)));
        }
    }

    fn on_exit(&mut self, _gl: Option<&eframe::glow::Context>) {
        self.keep_awake.set_active(false);
        {
            let (lock, cvar) = &*self.shared;
            let mut data = lock.lock().unwrap();
            data.stop_thread = true;
            data.config.save();
            cvar.notify_one();
        }
        if let Some(worker) = self.worker.take() {
            let _ = worker.join();
        }
    }
}

#[derive(Default)]
struct KeepAwakeGuard {
    active: bool,
    #[cfg(target_os = "linux")]
    child: Option<std::process::Child>,
}

impl KeepAwakeGuard {
    fn set_active(&mut self, want_active: bool) {
        if self.active == want_active {
            return;
        }
        self.active = want_active;

        #[cfg(target_os = "windows")]
        {
            const ES_CONTINUOUS: u32 = 0x80000000;
            const ES_DISPLAY_REQUIRED: u32 = 0x00000002;
            unsafe extern "system" {
                fn SetThreadExecutionState(es_flags: u32) -> u32;
            }
            let flags = if want_active {
                ES_CONTINUOUS | ES_DISPLAY_REQUIRED
            } else {
                ES_CONTINUOUS
            };
            unsafe {
                SetThreadExecutionState(flags);
            }
        }

        #[cfg(target_os = "linux")]
        {
            if want_active {
                if let Ok(child) = std::process::Command::new("systemd-inhibit")
                    .args([
                        "--what=idle",
                        "--who=Tiketto",
                        "--why=Keep screen on",
                        "--mode=block",
                        "cat",
                    ])
                    .stdin(std::process::Stdio::piped())
                    .stdout(std::process::Stdio::null())
                    .stderr(std::process::Stdio::null())
                    .spawn()
                {
                    self.child = Some(child);
                }
            } else if let Some(mut child) = self.child.take() {
                let _ = child.kill();
                let _ = child.wait();
            }
        }
    }
}

impl Drop for KeepAwakeGuard {
    fn drop(&mut self) {
        self.set_active(false);
    }
}
