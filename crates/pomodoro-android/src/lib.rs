use std::path::PathBuf;
use std::sync::Mutex;
use std::time::Instant;

use jni::JNIEnv;
use jni::objects::{JClass, JString};
use jni::sys::{jboolean, jfloat, jint, jstring};
use pomodoro_core::config::AppConfig;
use pomodoro_core::i18n::Language;
use pomodoro_core::theme::ThemeId;
use pomodoro_core::timer::{TimerEngine, TimerMode, TimerTickResult};
use serde::Serialize;

struct CoreState {
    engine: TimerEngine,
    config: AppConfig,
    config_path: PathBuf,
}

static STATE: Mutex<Option<CoreState>> = Mutex::new(None);

#[derive(Serialize)]
struct Snapshot<'a> {
    mode: u8,
    status: u8,
    remaining_secs: u64,
    total_secs: u64,
    elapsed_ms: u64,
    formatted: String,
    fraction: f32,
    cycles: u32,
    cycles_long: u32,
    second_changed: bool,
    even_second: bool,
    completed_mode: i32,
    focus_min: u32,
    short_min: u32,
    long_min: u32,
    auto_breaks: bool,
    auto_focus: bool,
    count_skipped: bool,
    visual_alert: bool,
    keep_screen_on: bool,
    tick_sound: &'a str,
    bell_sound: &'a str,
    tick_vol: f32,
    bell_vol: f32,
    muted: bool,
    theme: usize,
    lang: usize,
}

fn build_snapshot(state: &CoreState, tick: TimerTickResult) -> String {
    let theme_idx = ThemeId::ALL_BUILTIN
        .iter()
        .position(|&t| t == state.config.theme)
        .unwrap_or(0);
    let lang_idx = Language::ALL
        .iter()
        .position(|&l| l == state.config.language)
        .unwrap_or(0);

    let snap = Snapshot {
        mode: state.engine.mode as u8,
        status: state.engine.status as u8,
        remaining_secs: state.engine.remaining_whole_secs(),
        total_secs: state.engine.total_duration_secs(),
        elapsed_ms: state.engine.elapsed_ms(),
        formatted: state.engine.remaining_formatted(),
        fraction: state.engine.remaining_fraction(),
        cycles: state.engine.completed_focus_cycles,
        cycles_long: state.config.cycles_before_long_break,
        second_changed: tick.second_changed,
        even_second: tick.is_even_second,
        completed_mode: tick.period_completed.map(|m| m as i32).unwrap_or(-1),
        focus_min: state.config.focus_minutes,
        short_min: state.config.short_break_minutes,
        long_min: state.config.long_break_minutes,
        auto_breaks: state.config.auto_start_breaks,
        auto_focus: state.config.auto_start_focus,
        count_skipped: state.config.count_skipped_focus,
        visual_alert: state.config.visual_alert,
        keep_screen_on: state.config.keep_screen_on,
        tick_sound: &state.config.tick_sound,
        bell_sound: &state.config.bell_sound,
        tick_vol: state.config.tick_volume,
        bell_vol: state.config.bell_volume,
        muted: state.config.muted,
        theme: theme_idx,
        lang: lang_idx,
    };
    serde_json::to_string(&snap).unwrap_or_else(|_| "{}".to_string())
}

fn to_jstring(env: &mut JNIEnv, s: &str) -> jstring {
    env.new_string(s)
        .map(|js| js.into_raw())
        .unwrap_or(std::ptr::null_mut())
}

#[unsafe(no_mangle)]
pub extern "system" fn Java_io_github_gbrielgustavo_tiketto_RustCore_init(
    mut env: JNIEnv,
    _class: JClass,
    config_dir: JString,
    system_lang: JString,
) -> jstring {
    let dir_str: String = env
        .get_string(&config_dir)
        .map(|s| s.into())
        .unwrap_or_else(|_| ".".to_string());
    let lang_str: String = env
        .get_string(&system_lang)
        .map(|s| s.into())
        .unwrap_or_else(|_| "en".to_string());
    let config_path = PathBuf::from(dir_str).join("config.json");
    let config = AppConfig::load_from_path_with_locale(&config_path, Some(&lang_str));
    let engine = TimerEngine::new(&config);

    let mut guard = STATE.lock().unwrap();
    let state = CoreState {
        engine,
        config,
        config_path,
    };
    let json = build_snapshot(&state, TimerTickResult::default());
    *guard = Some(state);
    to_jstring(&mut env, &json)
}

#[unsafe(no_mangle)]
pub extern "system" fn Java_io_github_gbrielgustavo_tiketto_RustCore_tick(
    mut env: JNIEnv,
    _class: JClass,
) -> jstring {
    let mut guard = STATE.lock().unwrap();
    let Some(state) = guard.as_mut() else {
        return to_jstring(&mut env, "{}");
    };
    let res = state.engine.update(Instant::now(), &state.config);
    let json = build_snapshot(state, res);
    to_jstring(&mut env, &json)
}

#[unsafe(no_mangle)]
pub extern "system" fn Java_io_github_gbrielgustavo_tiketto_RustCore_toggleRunPause(
    mut env: JNIEnv,
    _class: JClass,
) -> jstring {
    let mut guard = STATE.lock().unwrap();
    let Some(state) = guard.as_mut() else {
        return to_jstring(&mut env, "{}");
    };
    state.engine.toggle_run_pause(Instant::now());
    let json = build_snapshot(state, TimerTickResult::default());
    to_jstring(&mut env, &json)
}

#[unsafe(no_mangle)]
pub extern "system" fn Java_io_github_gbrielgustavo_tiketto_RustCore_reset(
    mut env: JNIEnv,
    _class: JClass,
) -> jstring {
    let mut guard = STATE.lock().unwrap();
    let Some(state) = guard.as_mut() else {
        return to_jstring(&mut env, "{}");
    };
    state.engine.reset_or_clear_cycles(&state.config);
    let json = build_snapshot(state, TimerTickResult::default());
    to_jstring(&mut env, &json)
}

#[unsafe(no_mangle)]
pub extern "system" fn Java_io_github_gbrielgustavo_tiketto_RustCore_skip(
    mut env: JNIEnv,
    _class: JClass,
) -> jstring {
    let mut guard = STATE.lock().unwrap();
    let Some(state) = guard.as_mut() else {
        return to_jstring(&mut env, "{}");
    };
    state.engine.skip_period(&state.config, Instant::now());
    let json = build_snapshot(state, TimerTickResult::default());
    to_jstring(&mut env, &json)
}

#[unsafe(no_mangle)]
pub extern "system" fn Java_io_github_gbrielgustavo_tiketto_RustCore_selectMode(
    mut env: JNIEnv,
    _class: JClass,
    mode: jint,
) -> jstring {
    let mut guard = STATE.lock().unwrap();
    let Some(state) = guard.as_mut() else {
        return to_jstring(&mut env, "{}");
    };
    state
        .engine
        .select_mode(TimerMode::from_u8(mode as u8), &state.config);
    let json = build_snapshot(state, TimerTickResult::default());
    to_jstring(&mut env, &json)
}

#[unsafe(no_mangle)]
pub extern "system" fn Java_io_github_gbrielgustavo_tiketto_RustCore_updateTimerConfig(
    mut env: JNIEnv,
    _class: JClass,
    focus: jint,
    short_break: jint,
    long_break: jint,
    cycles_long: jint,
    auto_breaks: jboolean,
    auto_focus: jboolean,
    count_skipped: jboolean,
) -> jstring {
    let mut guard = STATE.lock().unwrap();
    let Some(state) = guard.as_mut() else {
        return to_jstring(&mut env, "{}");
    };
    state.config.focus_minutes = focus.clamp(1, 240) as u32;
    state.config.short_break_minutes = short_break.clamp(1, 240) as u32;
    state.config.long_break_minutes = long_break.clamp(1, 240) as u32;
    state.config.cycles_before_long_break = cycles_long.clamp(1, 12) as u32;
    state.config.auto_start_breaks = auto_breaks != 0;
    state.config.auto_start_focus = auto_focus != 0;
    state.config.count_skipped_focus = count_skipped != 0;
    state.engine.apply_config_durations(&state.config);
    state.config.save_to_path(&state.config_path);
    let json = build_snapshot(state, TimerTickResult::default());
    to_jstring(&mut env, &json)
}

#[unsafe(no_mangle)]
pub extern "system" fn Java_io_github_gbrielgustavo_tiketto_RustCore_updateAudioConfig(
    mut env: JNIEnv,
    _class: JClass,
    tick_sound: JString,
    bell_sound: JString,
    tick_vol: jfloat,
    bell_vol: jfloat,
    muted: jboolean,
) -> jstring {
    let tick_s: String = env
        .get_string(&tick_sound)
        .map(|s| s.into())
        .unwrap_or_else(|_| "builtin:mechanical".to_string());
    let bell_s: String = env
        .get_string(&bell_sound)
        .map(|s| s.into())
        .unwrap_or_else(|_| "builtin:classic".to_string());

    let mut guard = STATE.lock().unwrap();
    let Some(state) = guard.as_mut() else {
        return to_jstring(&mut env, "{}");
    };
    state.config.tick_sound = tick_s;
    state.config.bell_sound = bell_s;
    state.config.tick_volume = tick_vol.clamp(0.0, 1.0);
    state.config.bell_volume = bell_vol.clamp(0.0, 1.0);
    state.config.muted = muted != 0;
    state.config.save_to_path(&state.config_path);
    let json = build_snapshot(state, TimerTickResult::default());
    to_jstring(&mut env, &json)
}

#[unsafe(no_mangle)]
pub extern "system" fn Java_io_github_gbrielgustavo_tiketto_RustCore_updateAppearance(
    mut env: JNIEnv,
    _class: JClass,
    theme_idx: jint,
    lang_idx: jint,
    visual_alert: jboolean,
    keep_screen_on: jboolean,
) -> jstring {
    let mut guard = STATE.lock().unwrap();
    let Some(state) = guard.as_mut() else {
        return to_jstring(&mut env, "{}");
    };
    if let Some(&theme) = ThemeId::ALL_BUILTIN.get(theme_idx as usize) {
        state.config.theme = theme;
    }
    if let Some(&lang) = Language::ALL.get(lang_idx as usize) {
        state.config.language = lang;
    }
    state.config.visual_alert = visual_alert != 0;
    state.config.keep_screen_on = keep_screen_on != 0;
    state.config.save_to_path(&state.config_path);
    let json = build_snapshot(state, TimerTickResult::default());
    to_jstring(&mut env, &json)
}
