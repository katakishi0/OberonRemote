//! Non-UI runtime: protocol, WebSocket server, controller capture and persistence.
#![allow(dead_code)]

pub mod input;
pub mod net;
pub mod protocol;
pub mod server;
pub mod settings;
pub mod update;
pub mod virtual_pad;

#[cfg(windows)]
pub mod xinput;

use std::collections::VecDeque;
use std::sync::atomic::{AtomicBool, AtomicU64, AtomicU8, Ordering};
use std::sync::Arc;
use std::time::{Duration, Instant};

use parking_lot::{Mutex, RwLock};

use protocol::{InputOptions, PadInput};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum LogLevel {
    Info,
    Ok,
    Warn,
    Error,
}

#[derive(Clone, Debug)]
pub struct LogLine {
    pub at: Instant,
    pub level: LogLevel,
    pub text: String,
}

#[derive(Default)]
pub struct LogBus {
    lines: Mutex<VecDeque<LogLine>>,
    version: AtomicU64,
}

impl LogBus {
    pub fn push(&self, level: LogLevel, text: impl Into<String>) {
        let mut lines = self.lines.lock();
        lines.push_front(LogLine {
            at: Instant::now(),
            level,
            text: text.into(),
        });
        while lines.len() > 500 {
            lines.pop_back();
        }
        self.version.fetch_add(1, Ordering::Relaxed);
    }

    pub fn snapshot(&self) -> (u64, Vec<LogLine>) {
        (
            self.version.load(Ordering::Relaxed),
            self.lines.lock().iter().cloned().collect(),
        )
    }

    pub fn clear(&self) {
        self.lines.lock().clear();
        self.version.fetch_add(1, Ordering::Relaxed);
    }
}

#[derive(Clone, Debug)]
pub enum Event {
    ClientConnected { addr: String },
    ClientDisconnected { addr: String },
    ControllerConnected { slot: usize, name: String },
    ControllerDisconnected { slot: usize, name: String },
    InputError { message: String },
}

#[derive(Default)]
pub struct EventBus {
    queue: Mutex<Vec<Event>>,
}

impl EventBus {
    pub fn send(&self, event: Event) {
        self.queue.lock().push(event);
    }

    pub fn drain(&self) -> Vec<Event> {
        std::mem::take(&mut *self.queue.lock())
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum Family {
    Xbox,
    PlayStation,
    Nintendo,
    Other,
    Virtual,
    #[default]
    Unknown,
}

#[derive(Clone, Debug, Default)]
pub struct PadView {
    pub connected: bool,
    pub name: String,
    pub family: Family,
    pub power: String,
    pub source: Source,
    pub input: PadInput,
    /// Rumble requested by the Xbox this frame: [left motor, right motor].
    pub rumble: [u8; 2],
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum Source {
    #[default]
    None,
    Gilrs,
    XInput,
    Virtual,
}

impl Source {
    pub fn label(self) -> &'static str {
        match self {
            Source::None => "",
            Source::Gilrs => {
                if cfg!(windows) {
                    "Windows.Gaming.Input"
                } else {
                    "gilrs / evdev"
                }
            }
            Source::XInput => "XInput",
            Source::Virtual => "Teclado",
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize, Default)]
pub enum XboxMode {
    #[default]
    Auto,
    PreferXInput,
    SdlOnly,
}

#[derive(Clone, Debug, Default)]
pub struct InputStatus {
    pub running: bool,
    pub gilrs_error: Option<String>,
    pub xinput_driver: String,
    pub xinput_available: [bool; 4],
    pub virtual_armed: bool,
    pub virtual_pulse: u8,
}

pub struct Runtime {
    pub server: Arc<ServerState>,
    pub bus: Arc<EventBus>,
    pub logs: Arc<LogBus>,
    pub options: RwLock<InputOptions>,
    pub pads: RwLock<[PadView; 4]>,
    pub status: RwLock<InputStatus>,
    pub virtual_enabled: AtomicBool,
    pub mouse_aim: AtomicBool,
    pub xbox_mode: AtomicU8,
    pub background_xinput: AtomicBool,
    pub keymap: RwLock<settings::KeyMap>,
    pub rumble_tests: Mutex<Vec<(usize, Instant, TestPattern)>>,
    pub shutdown: AtomicBool,
    pub demo: bool,
}

use server::ServerState;

impl Runtime {
    pub fn new(demo: bool) -> Arc<Self> {
        Arc::new(Self {
            server: ServerState::new(),
            bus: Arc::new(EventBus::default()),
            logs: Arc::new(LogBus::default()),
            options: RwLock::new(InputOptions::default()),
            pads: RwLock::new(Default::default()),
            status: RwLock::new(InputStatus::default()),
            virtual_enabled: AtomicBool::new(false),
            mouse_aim: AtomicBool::new(false),
            xbox_mode: AtomicU8::new(XboxMode::Auto as u8),
            background_xinput: AtomicBool::new(true),
            keymap: RwLock::new(settings::KeyMap::default()),
            rumble_tests: Mutex::new(Vec::new()),
            shutdown: AtomicBool::new(false),
            demo,
        })
    }

    pub fn log(&self) -> LogSink {
        LogSink(self.logs.clone())
    }

    /// Queues a rumble test on `slot` with the given pattern.
    pub fn test_rumble(&self, slot: usize, pattern: TestPattern) {
        self.rumble_tests
            .lock()
            .push((slot, Instant::now(), pattern));
    }
}

/// Test patterns for the rumble button.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum TestPattern {
    /// 0.6 s at 70 %.
    #[default]
    Short,
    /// 1.6 s at full strength.
    Long,
    /// Three 0.25 s bursts at full strength.
    Pulse,
}

impl TestPattern {
    pub const ALL: [TestPattern; 3] = [TestPattern::Short, TestPattern::Long, TestPattern::Pulse];

    pub fn label(self, lang: settings::Lang) -> &'static str {
        match self {
            TestPattern::Short => lang.pick("Curto", "Short"),
            TestPattern::Long => lang.pick("Longo", "Long"),
            TestPattern::Pulse => lang.pick("Pulsos", "Pulses"),
        }
    }

    pub fn duration(self) -> Duration {
        match self {
            TestPattern::Short => Duration::from_millis(600),
            TestPattern::Long => Duration::from_millis(1600),
            TestPattern::Pulse => Duration::from_millis(2000),
        }
    }

    /// 0..1 strength at `elapsed` after the test started.
    pub fn strength(self, elapsed: Duration) -> f32 {
        if elapsed >= self.duration() {
            return 0.0;
        }
        match self {
            TestPattern::Short => 0.7,
            TestPattern::Long => 1.0,
            TestPattern::Pulse => {
                let cycle = elapsed.as_millis() % 666;
                if cycle < 250 {
                    1.0
                } else {
                    0.0
                }
            }
        }
    }
}

/// Cheap cloneable logger handed to worker threads.
#[derive(Clone)]
pub struct LogSink(pub Arc<LogBus>);

impl LogSink {
    pub fn push(&self, level: LogLevel, text: impl Into<String>) {
        self.0.push(level, text);
    }
}
