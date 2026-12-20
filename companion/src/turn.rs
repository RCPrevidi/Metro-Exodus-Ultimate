//! 13: hybrid turning, as in John Unchained, a fork of RDRVR (its pose.cpp): the steps of the snap turn, but the view swings round to each
//! and eases into place. The mod's menu stays on SNAP and its angle is the step.
//!
//! The mod turns him, every frame, by (snap steps waiting) x (its angle) + (smooth turn's speed) x (the frame's time). The
//! steps waiting are taken away here before it looks, and come back as that speed. So for the mod it is a smooth turn, with
//! his hands and body as ever, and where the stick does not turn (menus, the weapon wheel, scenes) no step is ever waiting.
use crate::{cfg, game::*};
use std::sync::atomic::{AtomicI32, Ordering};
use std::sync::Mutex;
use std::time::Instant;

/// left to turn (radians), and the last frame that turned
static LEFT: Mutex<(f32, Option<Instant>)> = Mutex::new((0.0, None));

/// Just before the mod takes the steps of this frame.
pub unsafe fn steps() {
    if cfg::get().hybrid_turn <= 0.0 { return; }
    let n = (*(modv(TURN_STEPS) as *const AtomicI32)).swap(0, Ordering::AcqRel);
    if n == 0 { return; }
    let s: usize = rd(modv(TURN_SETTINGS));
    if !alive(s, 0x20) || !(-8..=8).contains(&n) { return; }
    let step = n as f32 * rd::<f32>(s + 0x1c).to_radians();
    if !step.is_finite() { return; }
    let mut l = LEFT.lock().unwrap_or_else(|e| e.into_inner());
    // a further push during a turn adds to it, up to half a circle
    l.0 = (l.0 + step).clamp(-std::f32::consts::PI, std::f32::consts::PI);
    l.1 = Some(Instant::now());
}

/// Around the frame's turn (its time in seconds): what the curve gives for this frame, as a speed.
pub unsafe fn frame(dt: f32, go: impl FnOnce() -> usize) -> usize {
    let c = cfg::get();
    let mut l = LEFT.lock().unwrap_or_else(|e| e.into_inner());
    // after a pause or a load no old turn is played
    if c.hybrid_turn <= 0.0 || l.1.is_some_and(|t| t.elapsed().as_secs_f32() > 0.25) { l.0 = 0.0; }
    if l.0 == 0.0 || !(dt > 0.0 && dt < 1.0) { drop(l); return go(); }
    // the mod counts no more than a tenth of a second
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
