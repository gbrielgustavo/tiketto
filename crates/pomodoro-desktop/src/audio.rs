use std::fs;
use std::io::Cursor;
use std::path::{Path, PathBuf};
use std::time::Duration;

use rodio::buffer::SamplesBuffer;
use rodio::{Decoder, OutputStream, OutputStreamHandle, Sink, Source};

const TICK_MECH: &[u8] = include_bytes!("../../../assets/sounds/tick_mechanical.wav");
const TOCK_MECH: &[u8] = include_bytes!("../../../assets/sounds/tock_mechanical.wav");
const TICK_WOOD: &[u8] = include_bytes!("../../../assets/sounds/tick_wood.wav");
const TOCK_WOOD: &[u8] = include_bytes!("../../../assets/sounds/tock_wood.wav");

const BELL_CLASSIC: &[u8] = include_bytes!("../../../assets/sounds/bell_classic.wav");
const BELL_SOFT: &[u8] = include_bytes!("../../../assets/sounds/bell_soft.wav");

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SoundOption {
    pub id: String,
    pub label: String,
}

#[derive(Clone)]
struct CachedAudio {
    channels: u16,
    sample_rate: u32,
    samples: Vec<f32>,
}

impl CachedAudio {
    fn from_wav_bytes(bytes: &'static [u8]) -> Option<Self> {
        let dec = Decoder::new(Cursor::new(bytes)).ok()?;
        let channels = dec.channels();
        let sample_rate = dec.sample_rate();
        let samples: Vec<f32> = dec.convert_samples().collect();
        Some(Self {
            channels,
            sample_rate,
            samples,
        })
    }

    fn to_source(&self) -> SamplesBuffer<f32> {
        SamplesBuffer::new(self.channels, self.sample_rate, self.samples.clone())
    }
}

pub struct AudioManager {
    _stream: Option<OutputStream>,
    handle: Option<OutputStreamHandle>,
    tick_sink: Option<Sink>,
    bell_sink: Option<Sink>,
    loop_sink: Option<Sink>,
    active_loop_id: Option<String>,
    cached_tick_mech: Option<CachedAudio>,
    cached_tock_mech: Option<CachedAudio>,
    cached_tick_wood: Option<CachedAudio>,
    cached_tock_wood: Option<CachedAudio>,
    cached_bell_classic: Option<CachedAudio>,
    cached_bell_soft: Option<CachedAudio>,
    pub tick_options: Vec<SoundOption>,
    pub bell_options: Vec<SoundOption>,
}

impl AudioManager {
    pub fn new() -> Self {
        let (stream, handle) = match OutputStream::try_default() {
            Ok((s, h)) => (Some(s), Some(h)),
            Err(_) => (None, None),
        };

        let tick_sink = handle.as_ref().and_then(|h| Sink::try_new(h).ok());
        let bell_sink = handle.as_ref().and_then(|h| Sink::try_new(h).ok());

        let mut manager = Self {
            _stream: stream,
            handle,
            tick_sink,
            bell_sink,
            loop_sink: None,
            active_loop_id: None,
            cached_tick_mech: CachedAudio::from_wav_bytes(TICK_MECH),
            cached_tock_mech: CachedAudio::from_wav_bytes(TOCK_MECH),
            cached_tick_wood: CachedAudio::from_wav_bytes(TICK_WOOD),
            cached_tock_wood: CachedAudio::from_wav_bytes(TOCK_WOOD),
            cached_bell_classic: CachedAudio::from_wav_bytes(BELL_CLASSIC),
            cached_bell_soft: CachedAudio::from_wav_bytes(BELL_SOFT),
            tick_options: Vec::new(),
            bell_options: Vec::new(),
        };
        manager.refresh_sounds();
        manager
    }

    pub fn refresh_sounds(&mut self) {
        self.tick_options = vec![
            SoundOption {
                id: "builtin:mechanical".into(),
                label: "Mecânico (Tic/Tac)".into(),
            },
            SoundOption {
                id: "builtin:wood".into(),
                label: "Madeira Suave (Tic/Tac)".into(),
            },
            SoundOption {
                id: "builtin:none".into(),
                label: "Sem Tic-Tac".into(),
            },
        ];

        self.bell_options = vec![
            SoundOption {
                id: "builtin:classic".into(),
                label: "Sino Clássico".into(),
            },
            SoundOption {
                id: "builtin:soft".into(),
                label: "Sino Suave".into(),
            },
        ];

        self.tick_options.extend(scan_custom_sounds("ticks"));
        self.bell_options.extend(scan_custom_sounds("bells"));
    }

    pub fn is_loop_tick(&self, sound_id: &str) -> bool {
        match sound_id {
            "builtin:mechanical" | "builtin:wood" | "builtin:none" => false,
            custom => {
                if let Some(path) = resolve_custom_path("ticks", custom)
                    && let Ok(file) = fs::File::open(path)
                    && let Ok(dec) = Decoder::new(std::io::BufReader::new(file))
                {
                    return dec
                        .total_duration()
                        .map(|d| d > Duration::from_millis(800))
                        .unwrap_or(true);
                }
                false
            }
        }
    }

    /// Synchronizes continuous loop playback with timer state (started/paused/muted/volume).
    pub fn sync_loop(&mut self, should_play: bool, sound_id: &str, volume: f32, muted: bool) {
        if !should_play || muted || volume <= 0.001 || !self.is_loop_tick(sound_id) {
            self.stop_loop();
            return;
        }

        if self.active_loop_id.as_deref() == Some(sound_id)
            && let Some(sink) = &self.loop_sink
            && !sink.empty()
        {
            sink.set_volume(volume.clamp(0.0, 1.0));
            return;
        }

        self.stop_loop();
        let Some(handle) = &self.handle else {
            return;
        };
        let Ok(sink) = Sink::try_new(handle) else {
            return;
        };

        let appended = if let Some(path) = resolve_custom_path("ticks", sound_id)
            && let Ok(file) = fs::File::open(path)
            && let Ok(src) = Decoder::new(std::io::BufReader::new(file))
        {
            sink.append(src.repeat_infinite());
            true
        } else {
            false
        };

        if appended {
            sink.set_volume(volume.clamp(0.0, 1.0));
            sink.play();
            self.loop_sink = Some(sink);
            self.active_loop_id = Some(sound_id.to_string());
        }
    }

    pub fn stop_loop(&mut self) {
        if let Some(sink) = self.loop_sink.take() {
            sink.stop();
        }
        self.active_loop_id = None;
    }

    /// Plays a single per-second tick (skipped for loop sounds since `sync_loop` handles them).
    pub fn play_tick(&mut self, sound_id: &str, is_even_second: bool, volume: f32, muted: bool) {
        if muted || volume <= 0.001 || sound_id == "builtin:none" || self.is_loop_tick(sound_id) {
            return;
        }
        self.play_tick_preview(sound_id, is_even_second, volume);
    }

    /// Plays a short preview of any tick sound (including loop sounds, capped to 2s).
    pub fn play_tick_preview(&mut self, sound_id: &str, is_even_second: bool, volume: f32) {
        if volume <= 0.001 || sound_id == "builtin:none" {
            return;
        }
        match sound_id {
            "builtin:mechanical" => {
                let cached = if is_even_second {
                    self.cached_tick_mech.clone()
                } else {
                    self.cached_tock_mech.clone()
                };
                if let Some(c) = cached {
                    self.play_cached_on_tick_sink(&c, volume);
                }
            }
            "builtin:wood" => {
                let cached = if is_even_second {
                    self.cached_tick_wood.clone()
                } else {
                    self.cached_tock_wood.clone()
                };
                if let Some(c) = cached {
                    self.play_cached_on_tick_sink(&c, volume);
                }
            }
            custom => {
                if let Some(path) = resolve_custom_path("ticks", custom) {
                    self.play_file_on_sink(true, &path, volume, Some(Duration::from_secs(2)));
                } else if let Some(c) = if is_even_second {
                    self.cached_tick_mech.clone()
                } else {
                    self.cached_tock_mech.clone()
                } {
                    self.play_cached_on_tick_sink(&c, volume);
                }
            }
        }
    }

    pub fn play_bell(&mut self, sound_id: &str, volume: f32, muted: bool) {
        if muted || volume <= 0.001 {
            return;
        }
        match sound_id {
            "builtin:classic" => {
                if let Some(c) = self.cached_bell_classic.clone() {
                    self.play_cached_on_bell_sink(&c, volume);
                }
            }
            "builtin:soft" => {
                if let Some(c) = self.cached_bell_soft.clone() {
                    self.play_cached_on_bell_sink(&c, volume);
                }
            }
            custom => {
                if let Some(path) = resolve_custom_path("bells", custom) {
                    self.play_file_on_sink(false, &path, volume, None);
                } else if let Some(c) = self.cached_bell_classic.clone() {
                    self.play_cached_on_bell_sink(&c, volume);
                }
            }
        }
    }

    fn ensure_tick_sink(&mut self) -> Option<&Sink> {
        if self.tick_sink.is_none()
            && let Some(h) = &self.handle
        {
            self.tick_sink = Sink::try_new(h).ok();
        }
        self.tick_sink.as_ref()
    }

    fn ensure_bell_sink(&mut self) -> Option<&Sink> {
        if self.bell_sink.is_none()
            && let Some(h) = &self.handle
        {
            self.bell_sink = Sink::try_new(h).ok();
        }
        self.bell_sink.as_ref()
    }

    fn play_cached_on_tick_sink(&mut self, cached: &CachedAudio, volume: f32) {
        if let Some(sink) = self.ensure_tick_sink() {
            sink.clear();
            sink.set_volume(volume.clamp(0.0, 1.0));
            sink.append(cached.to_source());
            sink.play();
        }
    }

    fn play_cached_on_bell_sink(&mut self, cached: &CachedAudio, volume: f32) {
        if let Some(sink) = self.ensure_bell_sink() {
            sink.clear();
            sink.set_volume(volume.clamp(0.0, 1.0));
            sink.append(cached.to_source());
            sink.play();
        }
    }

    fn play_file_on_sink(
        &mut self,
        is_tick: bool,
        path: &Path,
        volume: f32,
        max_dur: Option<Duration>,
    ) {
        let Ok(file) = fs::File::open(path) else {
            return;
        };
        let Ok(source) = Decoder::new(std::io::BufReader::new(file)) else {
            return;
        };
        let sink = if is_tick {
            self.ensure_tick_sink()
        } else {
            self.ensure_bell_sink()
        };
        if let Some(sink) = sink {
            sink.clear();
            sink.set_volume(volume.clamp(0.0, 1.0));
            if let Some(limit) = max_dur {
                sink.append(source.take_duration(limit));
            } else {
                sink.append(source);
            }
            sink.play();
        }
    }
}

fn sound_search_dirs(subfolder: &str) -> Vec<PathBuf> {
    let mut dirs = vec![
        pomodoro_core::config::AppConfig::sounds_dir().join(subfolder),
        PathBuf::from("sounds").join(subfolder),
    ];
    if let Ok(exe) = std::env::current_exe()
        && let Some(parent) = exe.parent()
    {
        let candidate = parent.join("sounds").join(subfolder);
        if !dirs.contains(&candidate) {
            dirs.push(candidate);
        }
    }
    dirs
}

fn is_supported_audio(path: &Path) -> bool {
    let Some(ext) = path.extension().and_then(|e| e.to_str()) else {
        return false;
    };
    matches!(
        ext.to_ascii_lowercase().as_str(),
        "wav" | "mp3" | "ogg" | "flac"
    )
}

fn scan_custom_sounds(subfolder: &str) -> Vec<SoundOption> {
    let mut options = Vec::new();
    let mut seen_names = Vec::new();

    for dir in sound_search_dirs(subfolder) {
        let Ok(entries) = fs::read_dir(&dir) else {
            continue;
        };
        for entry in entries.flatten() {
            let path = entry.path();
            if path.is_file()
                && is_supported_audio(&path)
                && let Some(file_name) = path.file_name().and_then(|n| n.to_str())
                && !seen_names.iter().any(|s| s == file_name)
            {
                seen_names.push(file_name.to_string());
                let stem = path
                    .file_stem()
                    .and_then(|s| s.to_str())
                    .unwrap_or(file_name);
                options.push(SoundOption {
                    id: format!("custom:{file_name}"),
                    label: format!("Custom: {stem}"),
                });
            }
        }
    }
    options
}

fn resolve_custom_path(subfolder: &str, id: &str) -> Option<PathBuf> {
    let file_name = id.strip_prefix("custom:")?;
    for dir in sound_search_dirs(subfolder) {
        let candidate = dir.join(file_name);
        if candidate.is_file() {
            return Some(candidate);
        }
    }
    None
}
