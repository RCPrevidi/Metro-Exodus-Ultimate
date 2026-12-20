//! 10 - faster bullets. A bullet is an object that flies: the game moves it by speed x time every frame and checks the whole
//! stretch, so a faster one skips nothing. Its speed (+0x14) is the weapon's times the ammunition's; the factor goes in
//! while the bullet is being made, before its tracer is given the same speed. Damage does not come from the speed.
use crate::{cfg, game::*, log, m::*};
use std::cell::Cell;
use std::sync::Mutex;

const SPEED: usize = 0x14;
const AT: usize = 0x380;
const FLOWN: usize = 0x3c0;
/// who fired it: links to entities (their address + 0xe0)
const BY: [usize; 3] = [0x3a0, 0x3a8, 0x3b0];
/// slower than this is no bullet: the ejected casings come this way too, at 3 m/s
const SLOW: f32 = 50.0;
thread_local! { static NEW: Cell<bool> = const { Cell::new(false) }; }

/// around the making of a bullet
pub unsafe fn make(f: impl FnOnce() -> usize) -> usize {
    NEW.set(true);
    let b = f();
    // (no tracer step on the way: now, then)
    faster(b);
    b
}
/// before its flight starts; also called for bullets long in the air, which are left alone
pub unsafe fn faster(b: usize) {
    if !NEW.replace(false) || !ok_ptr(b) { return; }
    let c = cfg::get();
    let Some(me) = Skel::get() else { return };
    let mine = BY.iter().any(|o| {
        let l: usize = rd(b + o);
        ok_ptr(l) && rd::<usize>(l) == me.entity + 0xe0
    });
    let k = if mine { c.bullet_speed } else { c.bullet_speed_others };
    let v: f32 = rd(b + SPEED);
    if !v.is_finite() || !(SLOW..=5000.0).contains(&v) { return; }
    if k != 1.0 { wr(b + SPEED, v * k); }
    if c.log_gun > 0.0 { *WATCH.lock().unwrap_or_else(|e| e.into_inner()) = (b, 0, rd(b + AT), Some(std::time::Instant::now())); }
    static TOLD: Mutex<Vec<(u32, bool)>> = Mutex::new(Vec::new());
    let mut t = TOLD.lock().unwrap_or_else(|e| e.into_inner());
    if t.len() < 24 && !t.contains(&(v as u32, mine)) {
        t.push((v as u32, mine));
        log(&format!("[bullet] {}: {:.0} -> {:.0} m/s, flies up to {:.0} m", if mine { "his" } else { "another's" }, v / crate::body::units(), v * k / crate::body::units(), rd::<f32>(b + 0x28) / crate::body::units()));
    }
}

static WATCH: Mutex<(usize, u32, V3, Option<std::time::Instant>)> = Mutex::new((0, 0, [0.0; 3], None));
/// With log_gun = 1: where the last bullet is, a few frames long.
pub unsafe fn watch() {
    let mut w = WATCH.lock().unwrap_or_else(|e| e.into_inner());
    if w.0 == 0 || !crate::craft::readable(w.0, 0x450) { return; }
    let (at, u) = (rd::<V3>(w.0 + AT), crate::body::units());
    log(&format!("[bullet] after {:.4} s: {:.2} m away, {:.2} m lower, flown {:.2} m", w.3.map_or(0.0, |t| t.elapsed().as_secs_f32()), len(sub(at, w.2)) / u, (w.2[1] - at[1]) / u, rd::<f32>(w.0 + FLOWN) / u));
    w.1 += 1;
    if w.1 > 14 { w.0 = 0; }
}
