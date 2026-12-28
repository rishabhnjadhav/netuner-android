//! JNI engine for Netuner on Android (replaces golib/netmerge).
mod engine;
mod autopause;
mod limit;
mod sched;

use engine::state;
use jni::{objects::{JClass, JString}, sys::{jboolean, jdouble, jint, jlong, jstring}, JNIEnv};
use std::time::Instant;

macro_rules! jni {
    ($name:ident($env:ident $(, $a:ident: $t:ty)*) $(-> $r:ty)? $body:block) => {
        #[no_mangle]
        pub extern "system" fn $name<'l>(#[allow(unused_mut, unused_variables)] mut $env: JNIEnv<'l>, _: JClass<'l> $(, $a: $t)*) $(-> $r)? $body
    };
}

fn text(env: &mut JNIEnv, s: &JString) -> String { env.get_string(s).map(Into::into).unwrap_or_default() }
fn java(env: &mut JNIEnv, s: String) -> jstring { env.new_string(s).map(|j| j.into_raw()).unwrap_or(std::ptr::null_mut()) }
fn throw(env: &mut JNIEnv, message: String) { let _ = env.throw_new("java/lang/Exception", message); }
fn mbps(s: &str) -> Option<f64> {
    match s.trim() { "off" | "unlimited" => Some(0.0), v => v.parse().ok().filter(|v: &f64| v.is_finite() && *v >= 0.0) }
}

jni!(Java_netuner_Netuner_setNetworks(env, js: JString<'l>) {
    let s = text(&mut env, &js);
    if let Err(e) = engine::set_networks(&s) { throw(&mut env, e); }
});
jni!(Java_netuner_Netuner_startMonitor(env) { engine::start_monitor(); });
jni!(Java_netuner_Netuner_start(env, fd: jlong, mtu: jlong) {
    if let Err(e) = engine::start(fd as i32, mtu as u16) { throw(&mut env, e.to_string()); }
});
jni!(Java_netuner_Netuner_pause(env) { engine::pause(); });
jni!(Java_netuner_Netuner_stop(env) { engine::pause(); engine::stop_monitor(); });
jni!(Java_netuner_Netuner_stats(env) -> jstring { let s = engine::stats(); java(&mut env, s) });
jni!(Java_netuner_Netuner_setAutoWeights(env, on: jboolean) {
    let mut s = state().sched.lock().unwrap();
    s.fixed.clear();
    if on == 0 { s.fixed.insert("*".into(), 1.0); } // any fixed weight turns measured weights off
});
jni!(Java_netuner_Netuner_setIPv6Mode(env, mode: JString<'l>) { let m = text(&mut env, &mode); *state().v6.lock().unwrap() = m; });
jni!(Java_netuner_Netuner_setLimit(env, name: JString<'l>, v: jdouble) {
    let n = text(&mut env, &name);
    engine::set_limit(n, v);
});
jni!(Java_netuner_Netuner_setLimitsJSON(env, js: JString<'l>) {
    let s = text(&mut env, &js);
    if let Ok(m) = serde_json::from_str(&s) { *state().limits.lock().unwrap() = m; engine::apply_limits(); }
});
jni!(Java_netuner_Netuner_limitsJSON(env) -> jstring {
    let s = serde_json::to_string(&*state().limits.lock().unwrap()).unwrap_or_default();
    java(&mut env, s)
});
jni!(Java_netuner_Netuner_parseLimit(env, t: JString<'l>) -> jdouble {
    let s = text(&mut env, &t);
    mbps(&s).unwrap_or_else(|| { throw(&mut env, "not a speed".into()); 0.0 })
});
jni!(Java_netuner_Netuner_newer(env, current: JString<'l>, tag: JString<'l>) -> jboolean {
    let parts = |s: String| s.trim_start_matches('v').split('.').map(|p| p.parse().unwrap_or(0)).collect::<Vec<u32>>();
    let (c, t) = (text(&mut env, &current), text(&mut env, &tag));
    (parts(t) > parts(c)) as jboolean
});
jni!(Java_netuner_Netuner_autoSetEnabled(env, enabled: jboolean, on: jboolean) {
    let mut a = state().auto.lock().unwrap();
    a.0 = enabled != 0;
    a.1.set_by_user(on != 0);
});
jni!(Java_netuner_Netuner_autoStart(env) {
    let mut a = state().auto.lock().unwrap();
    if a.0 { a.1.merging = false; }
});
jni!(Java_netuner_Netuner_autoUserSet(env, on: jboolean) { state().auto.lock().unwrap().1.set_by_user(on != 0); });
jni!(Java_netuner_Netuner_autoTick(env, on: jboolean) -> jint {
    let (links, moving) = state().sched.lock().unwrap().activity();
    let mut a = state().auto.lock().unwrap();
    if !a.0 { return 0; }
    a.1.update(Instant::now(), links, moving);
    match (on != 0, a.1.merging) { (true, false) => 1, (false, true) => 2, _ => 0 }
});
