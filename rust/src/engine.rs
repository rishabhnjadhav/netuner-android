//! Networks, probes and TUN forwarding.
use crate::{autopause::AutoPause, limit::Limiter, sched::{now, Flow, Sched, Slot, State}};
use ipstack::{IpStack, IpStackConfig, IpStackStream};
use serde_json::{json, Value};
use socket2::{Domain, Socket, Type};
use std::collections::{BTreeMap, HashMap};
use std::net::{SocketAddr, TcpStream, UdpSocket};
use std::os::fd::AsRawFd;
use std::sync::{atomic::{AtomicBool, AtomicU64, Ordering::SeqCst}, Arc, Mutex, OnceLock};
use std::{io, thread, time::{Duration, Instant}};
use tokio::io::{AsyncRead, AsyncReadExt, AsyncWrite, AsyncWriteExt};

#[link(name = "android")]
extern "C" { fn android_setsocknetwork(network: u64, fd: i32) -> i32; }

#[derive(Default)]
pub struct Totals { down: AtomicU64, up: AtomicU64, rate: Mutex<(u64, u64, f64, f64)> }

pub struct Shared {
    pub sched: Mutex<Sched>,
    pub auto: Mutex<(bool, AutoPause)>,
    pub limits: Mutex<BTreeMap<String, f64>>,
    pub v6: Mutex<String>,
    handles: Mutex<HashMap<u32, u64>>,
    totals: Mutex<HashMap<u32, Arc<Totals>>>,
    names: Mutex<HashMap<String, u32>>,
    monitoring: AtomicBool,
    stopper: Mutex<Option<tokio::sync::oneshot::Sender<()>>>,
    runtime: tokio::runtime::Runtime,
}

pub fn state() -> &'static Shared {
    static S: OnceLock<Shared> = OnceLock::new();
    S.get_or_init(|| Shared {
        sched: Default::default(), auto: Mutex::new((true, AutoPause::new())), limits: Default::default(),
        v6: Mutex::new("auto".into()), handles: Default::default(), totals: Default::default(),
        names: Default::default(), monitoring: AtomicBool::new(false), stopper: Mutex::new(None),
        runtime: tokio::runtime::Runtime::new().expect("tokio runtime"),
    })
}

pub fn set_networks(js: &str) -> Result<(), String> {
    let list: Vec<Value> = serde_json::from_str(js).map_err(|e| e.to_string())?;
    let s = state();
    let mut names = s.names.lock().unwrap();
    let mut handles = s.handles.lock().unwrap();
    let mut sched = s.sched.lock().unwrap();
    handles.clear();
    for n in &list {
        let name = n["name"].as_str().unwrap_or_default().to_string();
        let handle = n["handle"].as_str().and_then(|h| h.parse().ok()).ok_or("bad network handle")?;
        let next = names.len() as u32 + 1;
        let index = *names.entry(name.clone()).or_insert(next);
        handles.insert(index, handle);
        if !sched.slots.iter().any(|x| x.index == index) { sched.slots.push(Slot::new(name, index)); }
        for (f, key) in [(0, "v4"), (1, "v6")] {
            if n[key].as_bool() != Some(true) { sched.set_state(index, f, State::Down); }
        }
    }
    sched.slots.retain(|x| handles.contains_key(&x.index));
    drop(sched);
    apply_limits();
    Ok(())
}

pub fn set_limit(name: String, v: f64) {
    let mut l = state().limits.lock().unwrap();
    if v > 0.0 { l.insert(name, v); } else { l.remove(&name); }
    drop(l);
    apply_limits();
}

pub fn apply_limits() {
    let limits = state().limits.lock().unwrap();
    for slot in &state().sched.lock().unwrap().slots {
        slot.limit.rate.store((limits.get(&slot.name).copied().unwrap_or(0.0) * 125_000.0) as u64, SeqCst);
    }
}

fn pinned(index: u32, to: SocketAddr, kind: Type) -> io::Result<Socket> {
    let handle = *state().handles.lock().unwrap().get(&index).ok_or(io::ErrorKind::NetworkDown)?;
    let s = Socket::new(Domain::for_address(to), kind, None)?;
    // SAFETY: a live socket descriptor and a handle reported by Android.
    if unsafe { android_setsocknetwork(handle, s.as_raw_fd()) } != 0 { return Err(io::Error::last_os_error()); }
    Ok(s)
}

fn connect(index: u32, to: SocketAddr, secs: u64) -> io::Result<TcpStream> {
    let s = pinned(index, to, Type::STREAM)?;
    let _ = s.set_send_buffer_size(4 << 20); // the VPN's small default caps uploads
    s.connect_timeout(&to.into(), Duration::from_secs(secs))?;
    Ok(s.into())
}

pub fn start_monitor() {
    if state().monitoring.swap(true, SeqCst) { return; }
    thread::spawn(|| {
        let targets = [["1.1.1.1:443", "8.8.8.8:443"], ["[2606:4700:4700::1111]:443", "[2001:4860:4860::8888]:443"]];
        while state().monitoring.load(SeqCst) {
            let mut s = state().sched.lock().unwrap();
            s.tick();
            for slot in &mut s.slots {
                for f in 0..2 {
                    let every = match slot.state[f] { State::Unknown => 5, State::Down => 4, State::Up => 15 };
                    if slot.probed[f].is_some_and(|t| t.elapsed() < Duration::from_secs(every)) { continue; }
                    slot.probed[f] = Some(Instant::now());
                    let index = slot.index;
                    thread::spawn(move || {
                        let up = targets[f].iter().any(|t| connect(index, t.parse().unwrap(), 2).is_ok());
                        state().sched.lock().unwrap().probe_result(index, f, up);
                    });
                }
            }
            drop(s);
            thread::sleep(Duration::from_secs(1));
        }
    });
}

pub fn stop_monitor() { state().monitoring.store(false, SeqCst); }

fn totals(index: u32) -> Arc<Totals> { state().totals.lock().unwrap().entry(index).or_default().clone() }

/// The JSON that Stats.kt parses.
pub fn stats() -> String {
    let s = state();
    let limits = s.limits.lock().unwrap().clone();
    let rows = s.sched.lock().unwrap().snapshot();
    let out: Vec<Value> = rows.into_iter().map(|(index, name, v4, v6, active, total, failed, weight)| {
        let t = totals(index);
        let (down, up) = (t.down.load(SeqCst), t.up.load(SeqCst));
        let mut r = t.rate.lock().unwrap();
        let ms = now().saturating_sub(r.0);
        if ms >= 900 {
            // r = (time, down + up at that time, down rate, up rate); the low half holds `down`.
            let (old_down, old_up) = (r.1 & 0xffff_ffff, r.1 >> 32);
            let per = |new: u64, old: u64| (new & 0xffff_ffff).wrapping_sub(old) as u32 as f64 * 1000.0 / ms as f64;
            *r = (now(), (up << 32) | (down & 0xffff_ffff), per(down, old_down), per(up, old_up));
        }
        let word = |x: State| match x { State::Up => "up", State::Unknown => "checking", State::Down => "down" };
        json!({ "name": name, "state": word(v4), "state6": word(v6), "active": active, "total": total,
            "failed": failed, "bytesIn": down, "bytesOut": up, "rateIn": r.2, "rateOut": r.3,
            "weight": weight, "present": true, "limitMbps": limits.get(&name).copied().unwrap_or(0.0) })
    }).collect();
    Value::Array(out).to_string()
}

struct Picked { index: u32, flow: Flow, bytes: Arc<AtomicU64>, limit: Arc<Limiter> }

fn pick(f: usize, tried: &[u32]) -> Option<Picked> {
    state().sched.lock().unwrap().pick(f, tried).map(|(index, flow, bytes, limit)| Picked { index, flow, bytes, limit })
}

async fn count(p: &Picked, dir: usize, n: usize) {
    p.bytes.fetch_add(n as u64, SeqCst);
    let t = totals(p.index);
    let side = if dir == 0 { &t.up } else { &t.down };
    side.fetch_add(n as u64, SeqCst);
    let _ = p.flow.try_update(SeqCst, SeqCst, |v| (v != 0).then(now));
    tokio::time::sleep(p.limit.reserve(dir, n)).await;
}

async fn copy(mut r: impl AsyncRead + Unpin, mut w: impl AsyncWrite + Unpin, p: &Picked, dir: usize) -> io::Result<()> {
    let mut buf = vec![0; 64 * 1024];
    loop {
        let max = p.limit.chunk().min(buf.len());
        let n = r.read(&mut buf[..max]).await?;
        if n == 0 { break; }
        count(p, dir, n).await;
        w.write_all(&buf[..n]).await?;
    }
    p.flow.store(0, SeqCst);
    w.shutdown().await
}

/// Connects with failover.
fn dial(to: SocketAddr) -> Option<(TcpStream, Picked)> {
    let f = to.is_ipv6() as usize;
    let mut tried = Vec::new();
    while let Some(p) = pick(f, &tried) {
        match connect(p.index, to, 8) {
            Ok(c) => return Some((c, p)),
            Err(e) if e.kind() == io::ErrorKind::ConnectionRefused => return None,
            Err(_) => { state().sched.lock().unwrap().fail(p.index, f); tried.push(p.index); }
        }
    }
    None
}

async fn serve(stream: IpStackStream) -> io::Result<()> {
    let allowed = |to: SocketAddr| !to.is_ipv6() || match state().v6.lock().unwrap().as_str() {
        "on" => true, "off" => false, _ => state().sched.lock().unwrap().v6_covers_all() };
    match stream {
        IpStackStream::Tcp(app) => {
            let to = app.peer_addr();
            if !allowed(to) { return Ok(()); }
            let Ok(Some((up, p))) = tokio::task::spawn_blocking(move || dial(to)).await else { return Ok(()) };
            up.set_nonblocking(true)?;
            let (up_r, up_w) = tokio::net::TcpStream::from_std(up)?.into_split();
            let (app_r, app_w) = tokio::io::split(app);
            tokio::try_join!(copy(app_r, up_w, &p, 0), copy(up_r, app_w, &p, 1))?;
        }
        IpStackStream::Udp(mut app) => {
            let to = app.peer_addr();
            if !allowed(to) { return Ok(()); }
            let Some(p) = pick(to.is_ipv6() as usize, &[]) else { return Ok(()) };
            let socket: UdpSocket = pinned(p.index, to, Type::DGRAM)?.into();
            socket.connect(to)?;
            socket.set_nonblocking(true)?;
            let socket = tokio::net::UdpSocket::from_std(socket)?;
            let (mut a, mut b) = (vec![0; 65535], vec![0; 65535]);
            loop {
                tokio::select! {
                    n = app.read(&mut a) => { let n = n?; if n == 0 { break; } count(&p, 0, n).await; socket.send(&a[..n]).await?; }
                    n = socket.recv(&mut b) => { let n = n?; count(&p, 1, n).await; app.write_all(&b[..n]).await?; }
                    _ = tokio::time::sleep(Duration::from_secs(60)) => break,
                }
            }
        }
        _ => {}
    }
    Ok(())
}

pub fn start(fd: i32, mtu: u16) -> io::Result<()> {
    pause();
    start_monitor();
    let s = state();
    let _guard = s.runtime.enter();
    let mut config = tun::Configuration::default();
    config.raw_fd(fd);
    let device = tun::create_as_async(&config).map_err(io::Error::other)?;
    let mut stack_config = IpStackConfig::default();
    stack_config.mtu_unchecked(mtu);
    let mut stack = IpStack::new(stack_config, device);
    let (stop, mut stopped) = tokio::sync::oneshot::channel();
    *s.stopper.lock().unwrap() = Some(stop);
    s.runtime.spawn(async move {
        loop {
            tokio::select! {
                stream = stack.accept() => match stream { Ok(x) => { tokio::spawn(serve(x)); } Err(_) => break },
                _ = &mut stopped => break,
            }
        }
    });
    Ok(())
}

pub fn pause() {
    if let Some(stop) = state().stopper.lock().unwrap().take() { let _ = stop.send(()); }
}
