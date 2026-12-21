//! The arm goes where the hand is. The hand's place is the last word (the mod sets it on the controller, a climbing grip
//! pins it to the surface), after the arm was solved: what was left opened at the wrist. Here the arm is solved again,
//! up to the hand: the elbow bends, and only when the arm is too short does the upper arm get longer.
//! Only for a hand that grips a surface. The watch on the left arm is no part of these bones: an armband of its own hangs
//! on the player, the watch and two more on that. The game places it a moment later, on a worker thread, from the arm as
//! it was solved for the controller; `attached` puts it on the forearm as it is drawn.
use crate::{cfg, fingers::M, game::*, log, m::*};
use std::sync::Mutex;
use std::time::Instant;

struct Arm {
    upper: usize,
    fore: usize,
    hand: usize,
    /// turn with the upper arm, though they hang on the collarbone
    with: [usize; 2],
}
const ARMS: [Arm; 2] = [Arm { upper: 24, fore: 20, hand: 21, with: [207, 209] }, Arm { upper: 49, fore: 45, hand: 46, with: [244, 246] }];
/// the skeleton's own lengths, game units (the upper arm times his `upper_arm`)
const A0: f32 = 0.33;
const B: f32 = 0.31;

/// a turn that brings unit a onto unit b
fn turn(v: V3, a: V3, b: V3) -> V3 {
    let k = cross(a, b);
    let c = dot(a, b);
    if c < -0.999 { return mul(v, -1.0); }
    add(add(mul(v, c), cross(k, v)), mul(k, dot(k, v) / (1.0 + c)))
}

/// the forearm as it was put last (model space), and when
static PUT: Mutex<[Option<(M, Instant)>; 2]> = Mutex::new([None; 2]);
fn none_put(i: usize) { PUT.lock().unwrap_or_else(|e| e.into_inner())[i] = None; }
/// where the bones' final matrices lie
static MATS: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);
/// how the armband sits on the forearm: three axes and its place, seen from the bone. Taken while the arm is the game's
/// own and still; it slides a little (0.17 to 0.19 from the elbow) as the mod stretches the forearm, so the last one counts.
struct Fit {
    last: [V3; 4],
    same: u32,
    kept: Option<[V3; 4]>,
}
static FIT: Mutex<Fit> = Mutex::new(Fit { last: [[0.0; 3]; 4], same: 0, kept: None });

/// the forearm without the stretch the mod gives it: its axes one long
fn plain(m: M) -> M {
    let n = |v: V3| mul(v, 1.0 / len(v).max(1e-4));
    M { x: n(m.x), y: n(m.y), z: n(m.z), p: m.p }
}

/// the armband as the game placed it, as it was put here, and when
static TURN: Mutex<Option<([V3; 4], [V3; 4], Instant)>> = Mutex::new(None);

/// What is drawn of a thing in first person comes from a second matrix of its own (doubles, +0x7d8), copied out once a
/// frame. For the armband and all that hangs on it: the same move as the armband's, for the length of the copy.
/// Gives back what was there.
pub unsafe fn drawn(thing: usize) -> Option<[[f64; 4]; 4]> {
    let (was, new, t) = (*TURN.lock().unwrap_or_else(|e| e.into_inner()))?;
    if t.elapsed().as_secs_f32() > 0.06 { return None; }
    let mut on = thing;
    let mut left = 4;
    while rd::<usize>(on) != exe(ARMBAND_VT) {
        let link: usize = rd(on + 0x158);
        left -= 1;
        if left == 0 || !ok_ptr(link) { return None; }
        let up: usize = rd(link);
        if !ok_ptr(up) { return None; }
        on = up - 0xe0;
    }
    let d: [[f64; 4]; 4] = rd(thing + 0x7d8);
    let v = |i: usize| [d[i][0] as f32, d[i][1] as f32, d[i][2] as f32];
    let turn = |x: V3| add(add(mul(new[0], dot(was[0], x)), mul(new[1], dot(was[1], x))), mul(new[2], dot(was[2], x)));
    let off = sub(v(3), was[3]);
    if !(len(off) < 0.6) { return None; }
    let n = [turn(v(0)), turn(v(1)), turn(v(2)), add(new[3], turn(off))];
    if !n.iter().all(|a| fin(*a)) { return None; }
    let mut w = d;
    for i in 0..4 { for j in 0..3 { w[i][j] = n[i][j] as f64; } }
    wr(thing + 0x7d8, w);
    Some(d)
}

/// The game has just placed a thing that hangs on an entity: `at` is its world matrix, three axes, then the place.
pub unsafe fn attached(thing: usize, at: usize) {
    if rd::<usize>(thing) != exe(ARMBAND_VT) || at != thing + 0x100 { return; }
    let Some(k) = Skel::get() else { return };
    let link: usize = rd(thing + 0x158);
    if !ok_ptr(link) || rd::<usize>(link) != k.entity + 0xe0 { return; }
    let e = k.entity_matrix();
    let mut w: [[f32; 4]; 4] = rd(at);
    let put = PUT.lock().unwrap_or_else(|e| e.into_inner())[0].filter(|x| x.1.elapsed().as_secs_f32() < 0.06);
    let mut fit = FIT.lock().unwrap_or_else(|e| e.into_inner());
    let Some((m, put_at)) = put else {
        let mats = MATS.load(std::sync::atomic::Ordering::Relaxed);
        // (a level may have thrown the old ones away)
        if !alive(mats + ARMS[0].fore * 0x90, 0x30) { return; }
        let m = plain(M::read(mats + ARMS[0].fore * 0x90));
        let v = |i: usize| [w[i][0], w[i][1], w[i][2]];
        let on = |d: V3| [dot(m.x, d), dot(m.y, d), dot(m.z, d)];
        let now = [on(dir_to_model(&e, v(0))), on(dir_to_model(&e, v(1))), on(dir_to_model(&e, v(2))), on(sub(to_model(&e, v(3)), m.p))];
        if !now.iter().all(|a| fin(*a)) || len(now[3]) > 0.4 || (0..3).any(|i| (len(now[i]) - 1.0).abs() > 0.02) { return; }
        let still = (0..4).all(|i| len(sub(now[i], fit.last[i])) < if i == 3 { 0.0005 } else { 0.004 });
        fit.same = if still { fit.same + 1 } else { 0 };
        fit.last = now;
        if fit.same == 20 {
            if fit.kept.is_none() || cfg::get().log_body > 0.0 { log(&format!("[arm] the armband sits {:.3} from the elbow: {:.3?}", len(now[3]), now[3])); }
            fit.kept = Some(now);
        }
        return;
    };
    let Some(f) = fit.kept else { return };
    let m = plain(m);
    let out = |l: V3| -> V3 {
        let d = add(add(mul(m.x, l[0]), mul(m.y, l[1])), mul(m.z, l[2]));
        std::array::from_fn(|i| e[0][i] * d[0] + e[1][i] * d[1] + e[2][i] * d[2])
    };
    let o = out(f[3]);
    let at_elbow: V3 = std::array::from_fn(|i| e[0][i] * m.p[0] + e[1][i] * m.p[1] + e[2][i] * m.p[2] + e[3][i]);
    let new = [out(f[0]), out(f[1]), out(f[2]), add(at_elbow, o)];
    if !new.iter().all(|a| fin(*a)) { return; }
    if cfg::get().log_body > 1.0 {
        extern "system" { fn GetCurrentThreadId() -> u32; }
        log(&format!("[armband] thread {} was {:.3?} put {:.3?}, arm put {:.2} ms ago", GetCurrentThreadId(), [w[3][0], w[3][1], w[3][2]], new[3], put_at.elapsed().as_secs_f32() * 1000.0));
    }
    let was: [V3; 4] = std::array::from_fn(|i| [w[i][0], w[i][1], w[i][2]]);
    *TURN.lock().unwrap_or_else(|e| e.into_inner()) = Some((was, new, Instant::now()));
    for i in 0..4 { w[i][..3].copy_from_slice(&new[i]); }
    wr(at, w);
}

pub unsafe fn to_hands(k: &Skel, mats: usize, on: [bool; 2]) {
    let which = cfg::get().arm_stretch;
    #[allow(non_snake_case)]
    let A = A0 * cfg::get().upper_arm;
    MATS.store(mats, std::sync::atomic::Ordering::Relaxed);
    let mat = |b: usize| mats + b * 0x90;
    for (i, arm) in ARMS.iter().enumerate() {
        if !on[i] || which < if i == 1 { 1.0 } else { 2.0 } { none_put(i); continue; }
        let (s, e, t) = (M::read(mat(arm.upper)).p, M::read(mat(arm.fore)).p, M::read(mat(arm.hand)).p);
        if ![s, e, t].iter().all(|p| fin(*p)) { continue; }
        let (a0, gap) = (len(sub(e, s)), (len(sub(t, e)) - B).abs());
        let d = len(sub(t, s));
        if !(0.05..1.5).contains(&a0) || !(0.03..2.0).contains(&d) { continue; }
        // the arm is whole as it is
        if gap < 0.004 && (a0 - A).abs() < 0.004 { PUT.lock().unwrap_or_else(|e| e.into_inner())[i] = Some((M::read(mat(arm.fore)), Instant::now())); continue; }
        let way = mul(sub(t, s), 1.0 / d);
        let full = (A + B) * 0.998;
        let e1 = if d < full {
            // the elbow on the side it is on
            let x = ((A * A - B * B + d * d) / (2.0 * d)).clamp(-A, A);
            let h = (A * A - x * x).max(0.0).sqrt();
            let off = sub(sub(e, s), mul(way, dot(sub(e, s), way)));
            let l = len(off);
            let side = if l > 0.004 { mul(off, 1.0 / l) } else {
                let dn = sub([0.0, -1.0, 0.0], mul(way, -way[1]));
                mul(dn, 1.0 / len(dn).max(1e-3))
            };
            add(s, add(mul(way, x), mul(side, h)))
        } else { sub(t, mul(way, B)) };
        let a1 = len(sub(e1, s));
        let (u0, u1) = (mul(sub(e, s), 1.0 / a0), mul(sub(e1, s), 1.0 / a1.max(1e-4)));
        let f = sub(t, e);
        let fl = len(f);
        let x = M::read(mat(arm.fore)).x;
        let f0 = if fl > 0.02 && gap < 0.02 { mul(f, 1.0 / fl) } else { mul(x, 1.0 / len(x).max(1e-4)) };
        let f1 = mul(sub(t, e1), 1.0 / len(sub(t, e1)).max(1e-4));
        static SAID: Mutex<Option<Instant>> = Mutex::new(None);
        if cfg::get().log_body > 0.0 {
            let mut q = SAID.lock().unwrap_or_else(|e| e.into_inner());
            if q.is_none_or(|t| t.elapsed().as_secs_f32() > 0.2) {
                *q = Some(Instant::now());
                log(&format!("[arm] {}: shoulder to hand {d:.3}, upper {a0:.3} -> {a1:.3}, wrist gap was {gap:.3}, elbow moved {:.3}", ["left", "right"][i], len(sub(e1, e))));
            }
        }
        // the upper arm: turned about the shoulder and stretched along itself
        let long = a1 / a0;
        let upper = |v: V3| turn(add(v, mul(u0, dot(v, u0) * (long - 1.0))), u0, u1);
        let under_fore = k.under(arm.fore);
        let under_hand = k.under(arm.hand);
        let mut bones: Vec<usize> = k.under(arm.upper).into_iter().filter(|b| *b != arm.fore && !under_fore.contains(b)).collect();
        bones.push(arm.upper);
        bones.extend(arm.with);
        for w in arm.with { bones.extend(k.under(w)); }
        for b in bones {
            let m = M::read(mat(b));
            M { x: upper(m.x), y: upper(m.y), z: upper(m.z), p: add(s, upper(sub(m.p, s))) }.write(mat(b));
        }
        // the forearm: its own length, from the new elbow to the hand
        let fore = |v: V3| turn(v, f0, f1);
        for b in under_fore.into_iter().filter(|b| *b != arm.hand && !under_hand.contains(b)).chain([arm.fore]) {
            let m = M::read(mat(b));
            M { x: fore(m.x), y: fore(m.y), z: fore(m.z), p: add(e1, fore(sub(m.p, e))) }.write(mat(b));
        }
        PUT.lock().unwrap_or_else(|e| e.into_inner())[i] = Some((M::read(mat(arm.fore)), Instant::now()));
    }
}
