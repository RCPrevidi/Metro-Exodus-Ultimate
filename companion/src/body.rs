//! 1 - elbows. The mod lengthens the arms to reach the hands and never moves the shoulders, which the standing
//! animation keeps 17 cm behind the eyes, off-centre and up by the neck: so the arm is always at full stretch, and the
//! engine's solver only bends an elbow while the hand is within the arm's length. Here the chest bone (both shoulders,
//! neck) is put where a person's would be under the headset, before the mod's own pass measures anything.
//! Both collarbones are moved, not the chest bone: the camera's height follows the neck, so a moved chest sinks the
//! view a little more every frame.
use crate::{cfg, game::*, m::*};
use std::sync::Mutex;
use std::time::Instant;

const CHEST: usize = 53;
const CLAV: [usize; 2] = [3, 28];
/// the bones moved: both collarbones, then both upper arms
const MOVED: [usize; 4] = [3, 28, UPPER_L, UPPER_R];
const UPPER_L: usize = 24;
const UPPER_R: usize = 49;
const ARM: f32 = 0.64; // 0.33 + 0.31, the skeleton's own
const UPPER: f32 = 0.33;
/// the arm's length with his upper arm (game units)
pub fn arm() -> f32 { ARM - UPPER + UPPER * cfg::get().upper_arm }

struct S {
    at: [usize; 4],
    base: [V3; 4],
    wrote: [V3; 4],
    blend: f32,
    last: Option<Instant>,
    logged: Option<Instant>,
    /// the bones that hang right on an upper arm (the elbow's way), their places as the animation left them and as written
    near: Vec<(usize, V3, V3)>,
}
static ST: Mutex<S> = Mutex::new(S { at: [0; 4], base: [[0.0; 3]; 4], wrote: [[0.0; 3]; 4], blend: 0.0, last: None, logged: None, near: Vec::new() });

/// real metres -> game units, as the mod has it for the player's world scale setting
pub fn units() -> f32 {
    let v: f32 = unsafe { rd(modv(UNITS)) };
    if v > 0.5 && v < 2.0 { v } else { 1.136 }
}

pub unsafe fn before_arms(pose: usize) {
    let c = cfg::get();
    let Some(k) = Skel::get() else { return };
    if k.pose != pose { return; }
    let mut s = ST.lock().unwrap_or_else(|e| e.into_inner());
    let mut at = [0usize; 4];
    for i in 0..4 {
        let Some(a) = k.local(MOVED[i]) else { return };
        at[i] = a;
    }
    // the animation may not have written the bones since: take the offset from the last pass back out first
    for i in 0..4 {
        if s.at[i] == at[i] && rd::<V3>(at[i] + 0x10) == s.wrote[i] {
            wr(at[i] + 0x10, s.base[i]);
        }
    }
    s.at = [0; 4];
    for (a, base, wrote) in std::mem::take(&mut s.near) {
        if rd::<V3>(a + 0x10) == wrote { wr(a + 0x10, base); }
    }
    leak_fix(&k);

    let dt = s.last.map(|t| t.elapsed().as_secs_f32()).unwrap_or(0.0).min(0.1);
    s.last = Some(Instant::now());
    let hands = [2u16, 3].iter().any(|i| k.target(*i).is_some_and(|t| t.0 > 0.5));
    let want = if hands { c.body } else { 0.0 };
    let step = if c.body_blend_seconds > 0.0 { dt / c.body_blend_seconds } else { 1.0 };
    s.blend += (want - s.blend).clamp(-step, step);
    if s.blend <= 0.0 { return; }

    let (Some(l), Some(r)) = (k.bone(UPPER_L), k.bone(UPPER_R)) else { return };
    let Some(par) = k.bone(CHEST) else { return };
    let e = k.entity_matrix();
    let cam = camera();
    let eye = to_model(&e, cam.pos);
    // an attached or scripted camera is nowhere near the body
    if !fin(eye) || len(sub(eye, l.p)) > 0.9 { return; }
    let (fwd, up) = (dir_to_model(&e, cam.fwd), dir_to_model(&e, cam.up));
    let u = units();
    // the neck's pivot hangs under and behind the eyes and tilts with the head; the shoulders hang straight below it
    let neck = sub(sub(eye, mul(up, c.neck_down * u)), mul(fwd, c.neck_back * u));
    let mid = add(neck, [0.0, -c.shoulder_down * u, c.shoulder_forward * u]);
    let have = mul(add(l.p, r.p), 0.5);
    let mut d = mul(sub(mid, have), s.blend);
    let n = len(d);
    if n > 0.45 { d = mul(d, 0.45 / n); }
    // the vest hangs on the collarbones and folds over the arm when they go far: they take what it bears, the upper arms
    // the rest
    let vest = add(neck, [0.0, -c.vest_down * u, c.vest_forward * u]);
    let mut dv = mul(sub(vest, have), s.blend);
    let nv = len(dv);
    if nv > 0.45 { dv = mul(dv, 0.45 / nv); }
    let (Some(cl), Some(cr)) = (k.bone(CLAV[0]), k.bone(CLAV[1])) else { return };
    let rest = sub(d, dv);
    let off = [unrot(par.q, dv), unrot(par.q, dv), unrot(cl.q, rest), unrot(cr.q, rest)];
    if !off.iter().all(|o| fin(*o)) { return; }
    for i in 0..4 {
        let base: V3 = rd(at[i] + 0x10);
        s.base[i] = base;
        s.wrote[i] = add(base, off[i]);
        wr(at[i] + 0x10, s.wrote[i]);
    }
    s.at = at;
    // a shorter upper arm: what hangs right on it (the elbow, the twist bones) comes nearer the shoulder, before the mod
    // and the engine solve the arm, so the elbow bends where a shorter real arm's would
    let f = 1.0 + (c.upper_arm - 1.0) * s.blend;
    if (f - 1.0).abs() > 0.001 {
        for up in [UPPER_L, UPPER_R] {
            for b in k.under(up).into_iter().filter(|b| k.parent(*b) == Some(up)) {
                let Some(a) = k.local(b) else { continue };
                let base: V3 = rd(a + 0x10);
                let wrote = mul(base, f);
                wr(a + 0x10, wrote);
                s.near.push((a, base, wrote));
            }
        }
    }
    if c.log_body > 0.0 && s.logged.map_or(true, |t| t.elapsed().as_secs_f32() > 1.0) {
        s.logged = Some(Instant::now());
        let far = |i: u16, sh: V3| k.target(i).map(|t| len(sub(to_model(&e, t.1), add(sh, d))) / arm()).unwrap_or(-1.0);
        crate::log(&format!("[body] eye {eye:.3?} shoulders were {have:.3?}, moved by {d:.3?}; hand / arm length: left {:.2} right {:.2}", far(2, l.p), far(3, r.p)));
    }
}

/// The mod reads the arms' reach from the skeleton at every level load, after it has itself written reach + 0.25 m
/// there: 0.64, 0.89, 1.14 ... Put its base back to the arm's own length (with his upper arm).
unsafe fn leak_fix(k: &Skel) {
    let arm = arm();
    for (side, chain) in [(0usize, 2usize), (1, 3)] {
        let a = modv(SKEL) + side * 0x318 + 0x158;
        let have: f32 = rd(a);
        // (at the model's own length only the leak, as before; a shorter arm also brings the reach down)
        let off = if cfg::get().upper_arm < 0.999 { (have - arm).abs() > 0.01 && have > 0.3 } else { have > arm + 0.01 };
        if off && have < 3.0 {
            wr(a, arm);
            if let Some(c) = k.chain_rec(chain) {
                let now: f32 = rd(c + 0x24);
                wr(c + 0x24, (now - (have - arm)).max(arm));
            }
            crate::log(&format!("[body] arm {side}: the mod had taken {have:.2} m for the arm's reach; now {arm:.2}"));
        }
    }
}
