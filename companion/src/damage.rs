//! 18: how much damage counts. Everything that hits him comes through one function of the game, everything that hits
//! anybody else through another; in both the hit says how much, of what kind and by whom. The number is changed on its way
//! in, so nothing that is kept (health, a creature's data, a save) is ever written. Three factors: what he does to others,
//! what creatures and people do to him, and all the rest (falls, fire, gas, what he does to himself).
use crate::{cfg, game::*, grabs, log};
use std::sync::Mutex;
use std::time::{Duration, Instant};

/// a hit: the link to who did it first, how much at +0x14, its kind at +0x32
const HOW_MUCH: usize = 0x14;
const KIND: usize = 0x32;

static SAFE: Mutex<Option<Instant>> = Mutex::new(None);
/// nothing hurts him for so long from now (the knife's dash)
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
/// One line for each kind of hit, and each one with log_damage = 1.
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

/// Something hits him. The game's answer 0 = it did not.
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
/// The knife's blow is on its way to somebody: what it takes off.
static BLADE: Mutex<Option<(usize, f32, Instant, bool)>> = Mutex::new(None);
pub fn blade(who: usize, much: f32) { *BLADE.lock().unwrap_or_else(|e| e.into_inner()) = Some((who, much, Instant::now(), false)); }
/// It has not arrived after a few frames (said once).
pub fn blade_waits() -> Option<usize> {
    let mut b = BLADE.lock().unwrap_or_else(|e| e.into_inner());
    let x = b.as_mut().filter(|b| !b.3 && b.2.elapsed().as_secs_f32() > 0.03 && b.2.elapsed().as_secs_f32() < 0.2)?;
    x.3 = true;
    Some(x.0)
}

thread_local! { static LAST: std::cell::Cell<(usize, f32)> = const { std::cell::Cell::new((0, 0.0)) }; }
/// The last step, after the game has made more or less of it for the part of the body that was met (a leg: a tenth). The
/// knife's is what it is, wherever it goes in.
pub unsafe fn takes_off(health: usize, hit: usize, f: impl FnOnce() -> usize) -> usize {
    let (h, much) = LAST.get();
    if h == 0 || h != health { return f(); }
    let was: f32 = rd(hit + HOW_MUCH);
    // some are not to die: the game leaves them a hundredth
    let left = rd::<f32>(health + 8) - was;
    if was < much && (left - 0.01).abs() < 1e-4 { return f(); }
    wr(hit + HOW_MUCH, much);
    let r = f();
    wr(hit + HOW_MUCH, was);
    if cfg::get().log_damage > 0.0 { log(&format!("[damage] the game would take {was:.3}, the knife takes {much:.3}: health {:.3}", rd::<f32>(health + 8))); }
    r
}
/// Something is hit that is not him: `health` is a part of it.
pub unsafe fn others(health: usize, hit: usize, f: impl FnOnce() -> usize) -> usize {
    let Some(me) = Skel::get().map(|k| k.entity) else { return f() };
    if health < 0x390 || health - 0x380 == me { return f(); }
    let was: f32 = rd(hit + HOW_MUCH);
    if !was.is_finite() || was <= 0.0 || who(hit) != me { return f(); }
    let k = cfg::get().damage_dealt;
    // the knife's blow is the game's quick attack, and that one takes a thousandth off a mutant (measured)
    let blade = { let mut b = BLADE.lock().unwrap_or_else(|e| e.into_inner()); b.take_if(|b| b.0 == health - 0x380 && b.2.elapsed().as_secs_f32() < 0.3 && rd::<u8>(hit + KIND) == 1) };
    let much = blade.map_or(was, |b| b.1) * k;
    tell(if blade.is_some() { "the knife's" } else { "his" }, hit, me, was, much);
    if much == was { return f(); }
    wr(hit + HOW_MUCH, much);
    if blade.is_some() { LAST.set((health, much)); }
    let r = f();
    LAST.set((0, 0.0));
    // (one hit can meet several: an explosion)
    wr(hit + HOW_MUCH, was);
    r
}
