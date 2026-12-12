//! Performance instrumentation: startup time, per-frame UI cost, memory.
//!
//! `chatcraft --bench [N]` loads the demo with N extra messages, scrolls
//! through the channel, prints a JSON report and exits.

use std::sync::OnceLock;

use web_time::Instant;

static PROCESS_START: OnceLock<Instant> = OnceLock::new();

pub fn mark_process_start() {
    PROCESS_START.get_or_init(Instant::now);
}

pub fn since_start_ms() -> f64 {
    PROCESS_START.get().map(|t| t.elapsed().as_secs_f64() * 1000.0).unwrap_or(0.0)
}

/// Resident set size in bytes (Linux; `None` elsewhere).
pub fn rss_bytes() -> Option<u64> {
    #[cfg(target_os = "linux")]
    {
        let statm = std::fs::read_to_string("/proc/self/statm").ok()?;
        let pages: u64 = statm.split_whitespace().nth(1)?.parse().ok()?;
        Some(pages * 4096)
    }
    #[cfg(not(target_os = "linux"))]
    {
        None
    }
}

/// Peak RSS in bytes (Linux).
pub fn peak_rss_bytes() -> Option<u64> {
    #[cfg(target_os = "linux")]
    {
        let status = std::fs::read_to_string("/proc/self/status").ok()?;
        let line = status.lines().find(|l| l.starts_with("VmHWM:"))?;
        let kb: u64 = line.split_whitespace().nth(1)?.parse().ok()?;
        Some(kb * 1024)
    }
    #[cfg(not(target_os = "linux"))]
    {
        None
    }
}

/// Rolling statistics over recent frames.
#[derive(Default)]
pub struct Stats {
    /// Window, GL context and fonts ready; app state constructed.
    pub app_ready_ms: Option<f64>,
    pub first_frame_ms: Option<f64>,
    pub frames: u64,
    recent: std::collections::VecDeque<f64>,
}

impl Stats {
    pub fn record(&mut self, ui_ms: f64) {
        if self.first_frame_ms.is_none() {
            self.first_frame_ms = Some(since_start_ms());
        }
        self.frames += 1;
        self.recent.push_back(ui_ms);
        if self.recent.len() > 240 {
            self.recent.pop_front();
        }
    }

    pub fn mean_ms(&self) -> f64 {
        if self.recent.is_empty() { 0.0 } else { self.recent.iter().sum::<f64>() / self.recent.len() as f64 }
    }

    pub fn p95_ms(&self) -> f64 {
        let mut v: Vec<f64> = self.recent.iter().copied().collect();
        if v.is_empty() {
            return 0.0;
        }
        v.sort_by(f64::total_cmp);
        v[((v.len() as f64 * 0.95) as usize).min(v.len() - 1)]
    }
}

/// Scripted benchmark state.
pub struct Bench {
    pub extra_messages: usize,
    pub phase: u32,
    pub frame_in_phase: u32,
    pub seeded: bool,
    pub idle_frames: u64,
    pub scroll_stats: Stats,
}

impl Bench {
    pub fn from_args() -> Option<Self> {
        let args: Vec<String> = std::env::args().collect();
        let pos = args.iter().position(|a| a == "--bench")?;
        let n = args.get(pos + 1).and_then(|s| s.parse().ok()).unwrap_or(5000);
        Some(Bench { extra_messages: n, phase: 0, frame_in_phase: 0, seeded: false, idle_frames: 0, scroll_stats: Stats::default() })
    }
}

pub fn mb(b: Option<u64>) -> String {
    b.map(|b| format!("{:.1} MB", b as f64 / 1_048_576.0)).unwrap_or_else(|| "n/a".into())
}
