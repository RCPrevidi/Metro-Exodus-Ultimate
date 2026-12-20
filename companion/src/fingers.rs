//! The hand that holds a surface: it stays where it took hold, its palm turned to the surface, and every finger closes
//! until it touches something (the mod closes fingers on props only).
use crate::{body, cfg, climb, game::*, log, m::*};
use std::sync::Mutex;
use std::time::Instant;

const HAND: [usize; 2] = [21, 46];
/// first joints, thumb first; each finger is three bones in a row
const ROOT: [[usize; 5]; 2] = [[4, 7, 10, 13, 16], [29, 32, 35, 38, 41]];
/// the mod's resting hand: the first joints (the other joints only bend)
const REST: [[Q; 5]; 2] = [
    [[-0.707, 0.058, -0.267, 0.653], [0.038, -0.109, 0.018, 0.993], [0.051, -0.099, 0.011, 0.994], [0.087, -0.160, -0.020, 0.983], [0.083, -0.194, -0.012, 0.977]],
    [[0.676, 0.091, 0.284, 0.674], [-0.038, -0.139, -0.017, 0.989], [-0.051, -0.127, -0.009, 0.991], [-0.084, -0.174, 0.019, 0.981], [-0.078, -0.194, 0.007, 0.978]],
];
/// bend of the three joints at curl 0 and 1, degrees (over the resting first joint)
const THUMB: [(f32, f32); 3] = [(-8.0, 18.0), (4.0, 45.0), (2.0, 50.0)];
const FINGER: [(f32, f32); 3] = [(-16.0, 62.0), (4.0, 98.0), (3.0, 62.0)];
const STEPS: usize = 14;

#[derive(Clone, Copy)]
struct Pin {
    /// the wrist and two of its axes (along the fingers, out of the palm), world
    p: V3,
    x: V3,
    z: V3,
    curl: [f32; 5],
    now: [f32; 5],
    id: u64,
    since: Instant,
    closed: u32,
}
struct S {
    pin: [Option<Pin>; 2],
    /// 0 = the mod's hand, 1 = the pinned one
    w: [f32; 2],
    last: Option<Instant>,
}
static ST: Mutex<S> = Mutex::new(S { pin: [None; 2], w: [0.0; 2], last: None });

fn norm(v: V3) -> V3 { mul(v, 1.0 / len(v).max(1e-6)) }
/// in the engine's (conjugate) convention, from the axes
fn quat_of(x: V3, z: V3) -> Q {
    let x = norm(x);
    let z = norm(sub(z, mul(x, dot(z, x))));
    let y = cross(z, x);
    let (m00, m11, m22) = (x[0], y[1], z[2]);
    let t = m00 + m11 + m22;
    let q = if t > 0.0 {
        let s = (t + 1.0).sqrt() * 2.0;
        [(y[2] - z[1]) / s, (z[0] - x[2]) / s, (x[1] - y[0]) / s, 0.25 * s]
    } else if m00 > m11 && m00 > m22 {
        let s = (1.0 + m00 - m11 - m22).sqrt() * 2.0;
        [0.25 * s, (y[0] + x[1]) / s, (z[0] + x[2]) / s, (y[2] - z[1]) / s]
    } else if m11 > m22 {
        let s = (1.0 + m11 - m00 - m22).sqrt() * 2.0;
        [(y[0] + x[1]) / s, 0.25 * s, (z[1] + y[2]) / s, (z[0] - x[2]) / s]
    } else {
        let s = (1.0 + m22 - m00 - m11).sqrt() * 2.0;
        [(z[0] + x[2]) / s, (z[1] + y[2]) / s, 0.25 * s, (x[1] - y[0]) / s]
    };
    conj(q)
}
fn nlerp(a: Q, b: Q, t: f32) -> Q {
    let d: f32 = (0..4).map(|i| a[i] * b[i]).sum();
    let s = if d < 0.0 { -1.0 } else { 1.0 };
    let q: [f32; 4] = std::array::from_fn(|i| a[i] * (1.0 - t) + b[i] * s * t);
    let n = q.iter().map(|x| x * x).sum::<f32>().sqrt().max(1e-6);
    q.map(|x| x / n)
}
/// a bend of the finger toward the palm
fn bend(deg: f32) -> Q { let h = deg.to_radians() * 0.5; [0.0, h.sin(), 0.0, h.cos()] }
fn joint(side: usize, f: usize, j: usize, c: f32) -> Q {
    let (a, b) = if f == 0 { THUMB[j] } else { FINGER[j] };
    let q = bend(a + (b - a) * c);
    if j == 0 { chain(conj(REST[side][f]), q) } else { q }
}
/// turn v by the smallest turn that brings a onto b, no more than `most` degrees
fn turn(v: V3, a: V3, b: V3, most: f32) -> V3 {
    let ax = cross(a, b);
    let l = len(ax);
    if l < 1e-4 { return v; }
    let ang = l.atan2(dot(a, b)).min(most.to_radians());
    let k = mul(ax, 1.0 / l);
    add(add(mul(v, ang.cos()), mul(cross(k, v), ang.sin())), mul(k, dot(k, v) * (1.0 - ang.cos())))
}
fn to_world(e: &[[f32; 4]; 4], p: V3) -> V3 { add(dir_world(e, p), [e[3][0], e[3][1], e[3][2]]) }
fn dir_world(e: &[[f32; 4]; 4], d: V3) -> V3 {
    std::array::from_fn(|i| e[0][i] * d[0] + e[1][i] * d[1] + e[2][i] * d[2])
}

/// Before the arms are solved: the pinned wrist is their target.
pub unsafe fn before_arms(pose: usize) {
    let Some(k) = Skel::get() else { return };
    if k.pose != pose { return; }
    let mut s = ST.lock().unwrap_or_else(|e| e.into_inner());
    let dt = s.last.map(|t| t.elapsed().as_secs_f32()).unwrap_or(0.0).min(0.1);
    s.last = Some(Instant::now());
    for i in 0..2 {
        let h = climb::hold(i);
        let on = h.is_some() && cfg::get().climb_hands > 0.0;
        if let (Some(h), true) = (&h, on) {
            if s.pin[i].is_none_or(|p| p.id != h.id) {
                s.pin[i] = None;
                s.w[i] = 0.0;
            }
        }
        let want = if on && s.pin[i].is_some() { 1.0 } else { 0.0 };
        s.w[i] += (want - s.w[i]).clamp(-dt / 0.10, dt / 0.08);
        if s.w[i] <= 0.0 && !on { s.pin[i] = None; }
        if let (Some(p), true) = (s.pin[i], s.w[i] > 0.0) {
            if let Some(a) = k.target_at(2 + i as u16) {
                let t: V3 = rd(a);
                wr(a, add(mul(t, 1.0 - s.w[i]), mul(p.p, s.w[i])));
            }
        }
    }
}

/// a bone's final matrix: rows with its axes in the columns and its place last, model space
#[derive(Clone, Copy)]
pub struct M {
    pub x: V3,
    pub y: V3,
    pub z: V3,
    pub p: V3,
}
impl M {
    pub unsafe fn read(a: usize) -> M {
        let m: [[f32; 4]; 3] = rd(a);
        let c = |i: usize| [m[0][i], m[1][i], m[2][i]];
        M { x: c(0), y: c(1), z: c(2), p: c(3) }
    }
    pub unsafe fn write(&self, a: usize) {
        let m: [[f32; 4]; 3] = std::array::from_fn(|i| [self.x[i], self.y[i], self.z[i], self.p[i]]);
        wr(a, m);
    }
    fn dir(&self, v: V3) -> V3 { add(add(mul(self.x, v[0]), mul(self.y, v[1])), mul(self.z, v[2])) }
    fn at(&self, v: V3) -> V3 { add(self.p, self.dir(v)) }
    fn back(&self, v: V3) -> V3 { [dot(self.x, v), dot(self.y, v), dot(self.z, v)] }
    fn then(&self, o: &M) -> M { M { x: self.dir(o.x), y: self.dir(o.y), z: self.dir(o.z), p: self.at(o.p) } }
    fn inv(&self) -> M {
        M { x: [self.x[0], self.y[0], self.z[0]], y: [self.x[1], self.y[1], self.z[1]], z: [self.x[2], self.y[2], self.z[2]], p: mul(self.back(self.p), -1.0) }
    }
    fn of(q: Q, p: V3) -> M { M { x: rot(q, [1.0, 0.0, 0.0]), y: rot(q, [0.0, 1.0, 0.0]), z: rot(q, [0.0, 0.0, 1.0]), p } }
    fn q(&self) -> Q { quat_of(self.x, self.z) }
}

/// After the bones' final matrices are made and the mod has set the wrists: the wrist's place and turn, and the fingers.
/// `locals` says whose bones these are; the matrices lie 0x90 apart, by bone id.
pub unsafe fn after_matrices(locals: usize, mats: usize) {
    let Some(k) = Skel::get() else { return };
    if k.locals != locals || !ok_ptr(mats) { return; }
    grips(&k, mats);
    crate::arms::to_hands(&k, mats, pinned());
    crate::knife::after_matrices(&k, mats);
}
/// the hands that are on a surface now
fn pinned() -> [bool; 2] {
    let s = ST.lock().unwrap_or_else(|e| e.into_inner());
    [0, 1].map(|i| s.pin[i].is_some() && s.w[i] > 0.0)
}
unsafe fn grips(k: &Skel, mats: usize) {
    let mut s = ST.lock().unwrap_or_else(|e| e.into_inner());
    if s.pin[0].is_none() && s.pin[1].is_none() && !climb::busy() { return; }
    let e = k.entity_matrix();
    let u = body::units();
    let mat = |b: usize| mats + b * 0x90;
    for i in 0..2 {
        let cur = M::read(mat(HAND[i]));
        if !fin(cur.p) || (len(cur.x) - 1.0).abs() > 0.2 { continue; }
        if s.pin[i].is_none() {
            let Some(h) = climb::hold(i) else { continue };
            if cfg::get().climb_hands <= 0.0 { continue; }
            let (x, z) = (dir_world(&e, cur.x), dir_world(&e, cur.z));
            let n = norm(h.n);
            // the palm to the surface
            let x = turn(x, z, mul(n, -1.0), 180.0);
            // on a wall the fingers point up, as a man's do; on a top, where the hand points
            let x = if n[1].abs() < 0.6 { add(mul(x, 0.6), [0.0, 1.0, 0.0]) } else { x };
            let z = mul(n, -1.0);
            let x = norm(sub(x, mul(z, dot(x, z))));
            // and onto it: only along its normal
            let w = to_world(&e, cur.p);
            let palm = add(w, add(mul(x, 0.075 * u), mul(z, 0.030 * u)));
            let off = dot(sub(palm, h.p), n).clamp(-0.25 * u, 0.25 * u);
            s.pin[i] = Some(Pin { p: sub(w, mul(n, off)), x, z, curl: [0.0; 5], now: [0.0; 5], id: h.id, since: Instant::now(), closed: 0 });
            log(&format!("[fingers] {} hand pinned: normal {:.2?}, {:.2} m moved onto the surface", ["left", "right"][i], n, -off / u));
            continue;
        }
        let w = s.w[i];
        if w <= 0.0 { continue; }
        let mut p = s.pin[i].unwrap();
        let want = quat_of(dir_to_model(&e, p.x), dir_to_model(&e, p.z));
        let at = add(mul(cur.p, 1.0 - w), mul(to_model(&e, p.p), w));
        let new = M::of(nlerp(cur.q(), want, w), at);
        // each finger's joints as they are: their own turns and lengths
        let mut own = [[M { x: [0.0; 3], y: [0.0; 3], z: [0.0; 3], p: [0.0; 3] }; 3]; 5];
        for f in 0..5 {
            let mut par = cur;
            for j in 0..3 {
                let m = M::read(mat(ROOT[i][f] + j));
                own[f][j] = par.inv().then(&m);
                par = m;
            }
        }
        // what hangs on the hand comes along
        let t = new.then(&cur.inv());
        for b in k.under(HAND[i]) { t.then(&M::read(mat(b))).write(mat(b)); }
        new.write(mat(HAND[i]));
        // the fingers: closed once the wrist has arrived, again a few times while it settles
        if w >= 1.0 && p.closed < 6 && p.since.elapsed().as_secs_f32() > 0.10 + 0.02 * p.closed as f32 {
            p.closed += 1;
            if let Some(c) = close(&e, i, &new, &own, u) {
                p.curl = c;
                if p.closed == 6 { log(&format!("[fingers] {} hand closed: thumb {:.2}, {:.2} {:.2} {:.2} {:.2}", ["left", "right"][i], c[0], c[1], c[2], c[3], c[4])); }
            }
        }
        // toward the curl found, not at once
        for f in 0..5 { p.now[f] += (p.curl[f] - p.now[f]).clamp(-0.12, 0.12); }
        s.pin[i] = Some(p);
        for f in 0..5 {
            let mut par = new;
            for j in 0..3 {
                let q = nlerp(own[f][j].q(), joint(i, f, j, p.now[f]), w);
                par = par.then(&M::of(q, own[f][j].p));
                par.write(mat(ROOT[i][f] + j));
            }
        }
    }
}

/// How far each finger bends before it meets something.
unsafe fn close(e: &[[f32; 4]; 4], side: usize, hand: &M, own: &[[M; 3]; 5], u: f32) -> Option<[f32; 5]> {
    let sc = climb::Scene::lock()?;
    let mut out = [0.0; 5];
    for f in 0..5 {
        let tip = if f == 0 { 0.026 } else { 0.022 };
        // points along the last two bones, in the world
        let at = |c: f32| -> [V3; 4] {
            let mut b = *hand;
            let mut o = [[0.0; 3]; 4];
            for j in 0..3 {
                b = b.then(&M::of(joint(side, f, j, c), own[f][j].p));
                if j == 1 { o[0] = b.at(mul(own[f][2].p, 0.5)); }
                if j == 2 { o[1] = b.p; o[2] = b.at([tip * 0.5, 0.0, 0.0]); o[3] = b.at([tip, 0.0, 0.0]); }
            }
            o.map(|p| to_world(e, p))
        };
        let r = 0.008 * u;
        let mut was = at(0.0);
        let mut c = 0.92;
        'steps: for n in 0..=STEPS {
            let t = n as f32 / STEPS as f32;
            let now = at(t);
            for j in 0..4 {
                let d = sub(now[j], was[j]);
                let dl = len(d);
                let dir = if dl > 1e-5 { mul(d, 1.0 / dl) } else { [0.0, -1.0, 0.0] };
                if sc.sweep(was[j], dir, r, dl.max(0.0015)).is_some() {
                    c = (t - 0.5 / STEPS as f32).max(0.0);
                    break 'steps;
                }
            }
            was = now;
        }
        out[f] = c.min(0.92);
    }
    // a finger beside one that rests on something does not make a fist of its own
    let raw = out;
    for f in 1..5 {
        let lo = raw[if f > 1 { f - 1 } else { 2 }].min(raw[if f < 4 { f + 1 } else { 3 }]);
        out[f] = raw[f].min(lo + 0.25);
    }
    out[0] = raw[0].min(raw[1].max(raw[2]) + 0.35);
    Some(out)
}
