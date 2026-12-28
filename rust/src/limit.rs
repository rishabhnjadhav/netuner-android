//! Per-adapter speed caps in Mbit/s, kept across restarts.
use std::collections::BTreeMap;
use std::sync::{atomic::{AtomicU64, Ordering::SeqCst}, Mutex};
use std::time::{Duration, Instant};
use std::{env, fs, io, path::PathBuf, thread};

#[derive(Default)]
pub struct Limiter {
    /// Bytes per second; 0 means unlimited.
    pub rate: AtomicU64,
    /// Upload and download are paced separately.
    next: [Mutex<Option<Instant>>; 2],
}

impl Limiter {
    pub fn chunk(&self) -> usize {
        match self.rate.load(SeqCst) { 0 => 128 * 1024, r => (r / 10).clamp(1500, 128 * 1024) as usize }
    }
    pub fn pace(&self, dir: usize, n: usize) {
        thread::sleep(self.reserve(dir, n));
    }
    /// How long to wait before sending `n` bytes.
    pub fn reserve(&self, dir: usize, n: usize) -> Duration {
        let rate = self.rate.load(SeqCst);
        if rate == 0 { return Duration::ZERO; }
        let now = Instant::now();
        let until = {
            let mut next = self.next[dir].lock().unwrap();
            let until = next.map_or(now, |t| t.max(now)) + Duration::from_secs_f64(n as f64 / rate as f64);
            *next = Some(until);
            until
        };
        until - now
    }
}

pub fn path() -> PathBuf {
    // Under sudo, use the calling user's file so `run`, `limit` and `tray` share it.
    env::var("SUDO_USER").ok().map(|u| PathBuf::from("/home").join(u).join(".config"))
        .or_else(|| env::var_os("XDG_CONFIG_HOME").map(PathBuf::from))
        .or_else(|| env::var_os("APPDATA").map(PathBuf::from)) // Windows
        .unwrap_or_else(|| PathBuf::from(env::var_os("HOME").unwrap_or_default()).join(".config"))
        .join("netuner/limits")
}

pub fn load() -> BTreeMap<String, f64> {
    fs::read_to_string(path()).unwrap_or_default().lines()
        .filter_map(|l| l.rsplit_once('='))
        .filter_map(|(n, v)| Some((n.to_string(), v.parse().ok()?)))
        .collect()
}

/// `netuner limit` lists caps; `netuner limit NAME MBIT|unlimited` sets or removes one.
pub fn command(args: &[String]) -> io::Result<()> {
    let bad = || io::Error::new(io::ErrorKind::InvalidInput, "usage: netuner limit [NAME MBIT|unlimited]");
    let mut all = load();
    match args {
        [] => all.iter().for_each(|(n, v)| println!("{n}: {v} Mbit/s")),
        [name, value] => {
            let mbit: f64 = if value == "unlimited" { 0.0 } else { value.parse().map_err(|_| bad())? };
            if !mbit.is_finite() || mbit < 0.0 { return Err(bad()); }
            if mbit == 0.0 { all.remove(name); } else { all.insert(name.clone(), mbit); }
            fs::create_dir_all(path().parent().ok_or_else(bad)?)?;
            fs::write(path(), all.iter().map(|(n, v)| format!("{n}={v}\n")).collect::<String>())?;
        }
        _ => return Err(bad()),
    }
    Ok(())
}
