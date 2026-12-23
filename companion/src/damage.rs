use crate::{cfg, game::*, grabs, log};
use std::sync::Mutex;
use std::time::{Duration, Instant};

const HOW_MUCH: usize = 0x14;
const KIND: usize = 0x32;

static SAFE: Mutex<Option<Instant>> = Mutex::new(None);
pub fn safe_for(seconds: f32) {
    let t = Instant::now() + Duration::from_secs_f32(seconds.clamp(0.0, 30.0));
    let mut s = SAFE.lock().unwrap_or_else(|e| e.into_inner());
    if s.is_none_or(|x| x < t) { *s = Some(t); }
}
pub fn safe() -> bool { SAFE.lock().unwrap_or_else(|e| e.into_inner()).is_some_and(|t| Instant::now() < t) }

unsafe fn who(hit: usize) -> usize {
    let l: usize = rd(hit);
    if !alive(l, 8) { return 0; }
    let e: usize = rd(l);
    if e > 0xe0 && object(e - 0xe0, 0x400) { e - 0xe0 } else { 0 }
}
unsafe fn tell(what: &str, hit: usize, by: usize, was: f32, now: f32) {
    static TOLD: Mutex<Vec<(String, u8, bool)>> = Mutex::new(Vec::new());
    let mut t = TOLD.lock().unwrap_or_else(|e| e.into_inner());
    let kind: u8 = rd(hit + KIND);
    let key = (what.to_string(), kind, by != 0);
    let new = !t.contains(&key) && t.len() < 64;
    if new { t.push(key); }
    if new || cfg::get().log_damage > 0.0 {
        let table = if by != 0 { rd::<usize>(by) - exe(0) } else { 0 };
        log(&format!("[damage] {what}: kind {kind}, {was:.4} -> {now:.4}, by {by:x} (table {table:x})"));
    }
}

pub unsafe fn his(player: usize, hit: usize, f: impl FnOnce() -> usize) -> usize {
    if !Skel::get().is_some_and(|k| k.entity == player) { return f(); }
    let c = cfg::get();
    let was: f32 = rd(hit + HOW_MUCH);
    if !was.is_finite() || was <= 0.0 { return f(); }
    let by = who(hit);
    if safe() {
        tell("kept off him", hit, by, was, 0.0);
        return 0;
    }
    let theirs = by != 0 && by != player && grabs::is_one(by);
    let k = if theirs { c.damage_enemies } else { c.damage_world };
    tell(if theirs { "a creature's" } else { "the surroundings'" }, hit, by, was, was * k);
    if k <= 0.0 { return 0; }
    if k != 1.0 { wr(hit + HOW_MUCH, was * k); }
    f()
}
static BLADE: Mutex<Option<(usize, f32, Instant, bool)>> = Mutex::new(None);
pub fn blade(who: usize, much: f32) { *BLADE.lock().unwrap_or_else(|e| e.into_inner()) = Some((who, much, Instant::now(), false)); }
pub fn blade_waits() -> Option<usize> {
    let mut b = BLADE.lock().unwrap_or_else(|e| e.into_inner());
    let x = b.as_mut().filter(|b| !b.3 && b.2.elapsed().as_secs_f32() > 0.03 && b.2.elapsed().as_secs_f32() < 0.2)?;
    x.3 = true;
    Some(x.0)
}

thread_local! { static LAST: std::cell::Cell<(usize, f32)> = const { std::cell::Cell::new((0, 0.0)) }; }
pub unsafe fn takes_off(health: usize, hit: usize, f: impl FnOnce() -> usize) -> usize {
    let (h, much) = LAST.get();
    if h == 0 || h != health { return f(); }
    let was: f32 = rd(hit + HOW_MUCH);
    let left = rd::<f32>(health + 8) - was;
    if was < much && (left - 0.01).abs() < 1e-4 { return f(); }
    wr(hit + HOW_MUCH, much);
    let r = f();
    wr(hit + HOW_MUCH, was);
    if cfg::get().log_damage > 0.0 { log(&format!("[damage] the game would take {was:.3}, the knife takes {much:.3}: health {:.3}", rd::<f32>(health + 8))); }
    r
}
pub unsafe fn others(health: usize, hit: usize, f: impl FnOnce() -> usize) -> usize {
    let Some(me) = Skel::get().map(|k| k.entity) else { return f() };
    if health < 0x390 || health - 0x380 == me { return f(); }
    let was: f32 = rd(hit + HOW_MUCH);
    if !was.is_finite() || was <= 0.0 || who(hit) != me { return f(); }
    let k = cfg::get().damage_dealt;
    let blade = { let mut b = BLADE.lock().unwrap_or_else(|e| e.into_inner()); b.take_if(|b| b.0 == health - 0x380 && b.2.elapsed().as_secs_f32() < 0.3 && rd::<u8>(hit + KIND) == 1) };
    let much = blade.map_or(was, |b| b.1) * k;
    tell(if blade.is_some() { "the knife's" } else { "his" }, hit, me, was, much);
    if much == was { return f(); }
    wr(hit + HOW_MUCH, much);
    if blade.is_some() { LAST.set((health, much)); }
    let r = f();
    LAST.set((0, 0.0));
    wr(hit + HOW_MUCH, was);
    r
}
