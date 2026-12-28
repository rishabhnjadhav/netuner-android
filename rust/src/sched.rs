//! Port of internal/engine/sched.go (without Game Mode, phone standby/saver and UDP tracking).
use crate::limit::Limiter;
use std::collections::{hash_map::RandomState, HashMap};
use std::hash::{BuildHasher, Hasher};
use std::sync::atomic::{AtomicU64, Ordering::SeqCst};
use std::sync::{Arc, OnceLock, Weak};
use std::time::{Duration, Instant};

pub const CONNECTING: u64 = u64::MAX;
const IDLE_MS: u64 = 2000;
const MIN_PEAK: f64 = 50_000.0;
const MIN_WEIGHT: f64 = 0.5;
const FAIL_COOLDOWN: Duration = Duration::from_secs(15);

pub fn now() -> u64 {
    static START: OnceLock<Instant> = OnceLock::new();
    START.get_or_init(Instant::now).elapsed().as_millis() as u64 + 1
}

/// Order is the selection tier.
#[derive(Clone, Copy, PartialEq, PartialOrd, Debug)]
pub enum State { Up, Unknown, Down }

/// 0 = released, CONNECTING, otherwise time of last data.
pub type Flow = Arc<AtomicU64>;

pub struct Slot {
    pub name: String,
    pub index: u32,
    pub state: [State; 2],
    pub probed: [Option<Instant>; 2],
    pub limit: Arc<Limiter>,
    total: u64,
    failed: u64,
    down_until: [Option<Instant>; 2],
    flows: [Vec<Weak<AtomicU64>>; 2],
    bytes: [Arc<AtomicU64>; 2],
    last: [u64; 2],
    rate: [f64; 2],
    peak: [f64; 2],
    weight: [f64; 2],
}

impl Slot {
    pub fn new(name: String, index: u32) -> Self {
        Slot { name, index, state: [State::Unknown; 2], probed: [None; 2], limit: Default::default(), total: 0, failed: 0,
            down_until: [None; 2], flows: Default::default(), bytes: Default::default(),
            last: [0; 2], rate: [0.0; 2], peak: [0.0; 2], weight: [1.0; 2] }
    }
    fn count(&self, f: usize, busy_only: bool) -> usize {
        let t = now();
        self.flows[f].iter().filter_map(Weak::upgrade).map(|a| a.load(SeqCst))
            .filter(|&v| v != 0 && (!busy_only || v == CONNECTING || t.saturating_sub(v) < IDLE_MS))
            .count()
    }
    fn tier(&self, f: usize) -> State {
        if self.down_until[f].is_some_and(|t| Instant::now() < t) { State::Down } else { self.state[f] }
    }
    fn limit_rate(&self) -> f64 { self.limit.rate.load(SeqCst) as f64 }
    fn cap_peak(&mut self, f: usize) {
        let cap = self.limit_rate();
        if cap > 0.0 { self.peak[f] = self.peak[f].min(cap); }
    }
}

#[derive(Default)]
pub struct Sched { pub slots: Vec<Slot>, pub fixed: HashMap<String, f64> }

impl Sched {
    pub fn pick(&mut self, f: usize, tried: &[u32]) -> Option<(u32, Flow, Arc<AtomicU64>, Arc<Limiter>)> {
        let auto = self.fixed.is_empty();
        let tier = self.slots.iter().filter(|s| !tried.contains(&s.index)).map(|s| s.tier(f))
            .min_by(|a, b| a.partial_cmp(b).unwrap_or(std::cmp::Ordering::Equal))?;
        let pool: Vec<usize> = (0..self.slots.len())
            .filter(|&i| !tried.contains(&self.slots[i].index) && self.slots[i].tier(f) == tier).collect();
        // Random start so ties do not follow the arrival pattern.
        let start = RandomState::new().build_hasher().finish() as usize % pool.len();
        let (mut best, mut score) = (pool[start], f64::INFINITY);
        for k in 0..pool.len() {
            let i = pool[(start + k) % pool.len()];
            let s = &self.slots[i];
            let w = if auto { s.weight[f] } else { *self.fixed.get(&s.name).unwrap_or(&1.0) };
            let v = (s.count(f, auto) + 1) as f64 / w;
            if v < score { (best, score) = (i, v); }
        }
        let s = &mut self.slots[best];
        let flow = Arc::new(AtomicU64::new(CONNECTING));
        s.flows[f].retain(|w| w.strong_count() > 0);
        s.flows[f].push(Arc::downgrade(&flow));
        s.total += 1;
        Some((s.index, flow, s.bytes[f].clone(), s.limit.clone()))
    }

    /// Called once a second.
    pub fn tick(&mut self) {
        const SEC: f64 = 1.0;
        for f in 0..2 {
            let n = self.slots.len();
            let busy_sum: usize = self.slots.iter().map(|s| s.count(f, true)).sum();
            let mut idle = vec![false; n];
            for (i, s) in self.slots.iter_mut().enumerate() {
                let total = s.bytes[f].load(SeqCst);
                let r = (total - s.last[f]) as f64 / SEC;
                s.last[f] = total;
                s.rate[f] = r;
                // A falling sample only counts on a link carrying at least its share.
                let fair = s.count(f, true) * n >= busy_sum;
                let p = s.peak[f];
                if r >= MIN_PEAK && r >= 0.05 * p && (r >= p || fair) {
                    let tau = if r < p { 30.0 } else { 2.0 };
                    s.peak[f] = if p == 0.0 { r } else { p + (r - p) * (1.0 - (-SEC / tau).exp()) };
                } else {
                    idle[i] = true;
                }
                s.cap_peak(f);
            }
            let max = self.slots.iter().map(|s| s.peak[f]).fold(0.0, f64::max);
            for (i, s) in self.slots.iter_mut().enumerate() {
                if idle[i] && s.peak[f] > 0.0 {
                    s.peak[f] = (s.peak[f] * 1.03).min(s.peak[f].max(0.5 * max));
                    s.cap_peak(f);
                }
            }
            let measured = n >= 2 && self.slots.iter().all(|s| s.peak[f] >= MIN_PEAK);
            for s in &mut self.slots {
                s.weight[f] = if !measured { 1.0 } else {
                    let cap = s.limit_rate();
                    let floor = if cap > 0.0 { (cap / max).min(MIN_WEIGHT).max(0.05) } else { MIN_WEIGHT };
                    (s.peak[f] / max).max(floor)
                };
            }
        }
    }

    /// (index, name, IPv4 state, IPv6 state, open flows, total, failed, weight) per adapter.
    #[allow(dead_code)] // used by the Android engine
    pub fn snapshot(&self) -> Vec<(u32, String, State, State, usize, u64, u64, f64)> {
        self.slots.iter().map(|s| (s.index, s.name.clone(), s.tier(0), s.tier(1),
            s.count(0, false) + s.count(1, false), s.total, s.failed, s.weight[0])).collect()
    }

    /// Links with IPv4 internet, and whether anything is moving.
    pub fn activity(&self) -> (usize, bool) {
        (self.slots.iter().filter(|s| s.state[0] == State::Up).count(),
            self.slots.iter().any(|s| s.rate[0] + s.rate[1] > 10_000.0))
    }

    /// One line per adapter for `status`.
    pub fn report(&self) -> String {
        self.slots.iter().map(|s| {
            let cap = match s.limit_rate() { r if r > 0.0 => format!("  limit {} Mbit/s", r * 8.0 / 1e6), _ => String::new() };
            format!("{:<14} v4 {:<8} v6 {:<8} via netuner {:6.1} Mbit/s  active {:3}  total {:5}  w {:.2}/{:.2}  failed {}{}\n",
                s.name, format!("{:?}", s.tier(0)).to_lowercase(), format!("{:?}", s.tier(1)).to_lowercase(),
                (s.rate[0] + s.rate[1]) * 8.0 / 1e6, s.count(0, false) + s.count(1, false), s.total,
                s.weight[0], s.weight[1], s.failed, cap)
        }).collect()
    }

    pub fn set_state(&mut self, index: u32, f: usize, state: State) {
        if let Some(s) = self.slots.iter_mut().find(|s| s.index == index) { s.state[f] = state; }
    }
    /// A passing probe clears the cooldown; a failure on a link still receiving data is set aside.
    pub fn probe_result(&mut self, index: u32, f: usize, up: bool) {
        if let Some(s) = self.slots.iter_mut().find(|s| s.index == index) {
            if up { (s.state[f], s.down_until[f]) = (State::Up, None); }
            else if s.rate[f] < MIN_PEAK { s.state[f] = State::Down; }
        }
    }
    pub fn fail(&mut self, index: u32, f: usize) {
        if let Some(s) = self.slots.iter_mut().find(|s| s.index == index) {
            s.down_until[f] = Some(Instant::now() + FAIL_COOLDOWN);
            s.failed += 1;
        }
    }
    #[allow(dead_code)] // for TUN traffic, not ported yet
    /// Every adapter that can carry IPv4 can also carry IPv6.
    pub fn v6_covers_all(&self) -> bool {
        self.slots.iter().any(|s| s.state[1] != State::Down)
            && self.slots.iter().all(|s| s.state[0] == State::Down || s.state[1] != State::Down)
    }
}
