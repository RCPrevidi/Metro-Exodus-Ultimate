use crate::{cfg, game::*};
use std::sync::atomic::{AtomicI32, Ordering};
use std::sync::Mutex;
use std::time::Instant;

static LEFT: Mutex<(f32, Option<Instant>)> = Mutex::new((0.0, None));

pub unsafe fn steps() {
    if cfg::get().hybrid_turn <= 0.0 { return; }
    let n = (*(modv(TURN_STEPS) as *const AtomicI32)).swap(0, Ordering::AcqRel);
    if n == 0 { return; }
    let s: usize = rd(modv(TURN_SETTINGS));
    if !alive(s, 0x20) || !(-8..=8).contains(&n) { return; }
    let step = n as f32 * rd::<f32>(s + 0x1c).to_radians();
    if !step.is_finite() { return; }
    let mut l = LEFT.lock().unwrap_or_else(|e| e.into_inner());
    l.0 = (l.0 + step).clamp(-std::f32::consts::PI, std::f32::consts::PI);
    l.1 = Some(Instant::now());
}

pub unsafe fn frame(dt: f32, go: impl FnOnce() -> usize) -> usize {
    let c = cfg::get();
    let mut l = LEFT.lock().unwrap_or_else(|e| e.into_inner());
    if c.hybrid_turn <= 0.0 || l.1.is_some_and(|t| t.elapsed().as_secs_f32() > 0.25) { l.0 = 0.0; }
    if l.0 == 0.0 || !(dt > 0.0 && dt < 1.0) { drop(l); return go(); }
    let dt = dt.min(0.1);
    let (v, ease, left) = (c.hybrid_turn_speed.to_radians(), c.hybrid_turn_ease.to_radians(), l.0.abs());
    let mut s = (v * dt).min(left * (1.0 - (-dt * v / ease).exp()));
    if left - s < 0.001 { s = left; }
    let part = s * l.0.signum();
    l.0 = if s >= left { 0.0 } else { l.0 - part };
    l.1 = Some(Instant::now());
    drop(l);
    let speed = modv(TURN_SPEED);
    let was: f32 = rd(speed);
    wr(speed, (if was.is_finite() { was } else { 0.0 }) + part / dt);
    let r = go();
    wr(speed, was);
    r
}
