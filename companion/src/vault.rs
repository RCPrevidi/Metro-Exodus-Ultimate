//! Getting over and onto things: only the body moves, no hand animation. A plan is a path for the feet that keeps the
//! eyes clear of the edge; while it runs the body's shapes collide with nothing (a man tucks his legs, a capsule can't).
//! The game's own vault (it plays its hands, and they drag the body) is caught where it is decided and becomes this one.
use crate::{cfg, climb::Scene, game::*, log, m::*, walk};
use std::sync::Mutex;
use std::time::Instant;

#[derive(Clone, Copy, Debug)]
pub struct Plan {
    /// where the feet go
    path: [V3; 4],
    /// the edge over the feet at the start, in game units
    pub high: f32,
    /// the edge's height in the world
    pub top: f32,
    /// down on the other side (else: standing on it)
    pub over: bool,
    fwd: V3,
    since: Instant,
    secs: f32,
    long: f32,
    /// the knife's dash: along the ground, and this fast (game units a second); 0 = a vault
    pub dash: f32,
}
fn flat(v: V3) -> V3 {
    let l = (v[0] * v[0] + v[2] * v[2]).sqrt();
    if l < 1e-4 { [0.0; 3] } else { [v[0] / l, 0.0, v[2] / l] }
}
fn hdist(a: V3, b: V3) -> f32 { ((a[0] - b[0]).powi(2) + (a[2] - b[2]).powi(2)).sqrt() }
const DOWN: V3 = [0.0, -1.0, 0.0];

/// How high over the soles an edge may be, and whether the game has already said yes to it.
pub struct Ask {
    pub min: f32,
    pub max: f32,
    pub game: bool,
    /// the edge's height over the soles as the game measured it (game units)
    pub hint: Option<f32>,
}

/// A way over or onto what is ahead. `eye_h`: the eyes over the feet. `wall`: a point on its face, when known.
pub unsafe fn plan(sc: &Scene, feet: V3, eye_h: f32, fwd: V3, wall: Option<V3>, ask: Ask, u: f32) -> Result<Plan, String> {
    let c = cfg::get();
    let eye = feet[1] + eye_h;
    // its face, and straight at it
    let mut dir = fwd;
    let mut at = wall;
    if at.is_none() {
        // the nearest thing ahead that is high enough to be worth it
        let mut near = f32::MAX;
        for h in [0.5, 0.75, 1.0, 1.25, 1.5] {
            if h < ask.min { continue }
            if let Some(x) = sc.sweep(add(feet, [0.0, h * u, 0.0]), fwd, 0.05 * u, 1.3 * u) {
                if x.d >= near - 0.03 * u { continue }
                near = x.d;
                let n = flat(mul(x.n, -1.0));
                dir = if x.d > 0.0 && x.n[1].abs() < 0.5 && dot(n, fwd) > 0.6 { n } else { fwd };
                at = Some(x.p);
            }
        }
    }
    let w = at.ok_or("no wall ahead")?;
    let fwd = dir;
    let on = |d: f32| [w[0] + fwd[0] * d, 0.0, w[2] + fwd[2] * d];
    // its top: looked for from the eyes down first (under a window's lintel), then from as high as he can climb
    let mut top = None;
    let mut why = "no top within reach";
    for from in [eye.min(feet[1] + (ask.max + 0.3) * u), feet[1] + (ask.max + 0.3) * u, feet[1] + (ask.max * 0.6) * u] {
        // the highest point near the face: on something thin (a chair's back, a rail) the ball slides off beside it
        for k in 0..10 {
            let p = on((k as f32 * 0.03 - 0.02) * u);
            match sc.sweep([p[0], from, p[2]], DOWN, 0.04 * u, from - feet[1] - ask.min * u * 0.9) {
                Some(t) if t.d <= 0.0 => why = "the wall goes on up",
                Some(t) if ask.hint.is_some_and(|h| (t.p[1] - feet[1] - h).abs() > 0.20 * u) => why = "not the edge the game means",
                Some(t) if t.n[1] < if ask.game { 0.3 } else { 0.6 } => why = "the top is too steep",
                Some(t) => if top.is_none_or(|y| t.p[1] > y) { top = Some(t.p[1]) },
                None => {}
            }
        }
        if top.is_some() { break }
    }
    let mut top = top.ok_or(why)?;
    // how deep it is: 0.1 steps until it drops away
    let deepest = c.vault_depth.max(0.4) + 0.05;
    let mut deep = f32::MAX;
    let mut d = 0.10;
    while d < deepest {
        let p = on(d * u);
        match sc.sweep([p[0], top + 0.30 * u, p[2]], DOWN, 0.04 * u, 0.50 * u) {
            None => { deep = d - 0.05; break; }
            Some(t) if t.d <= 0.0 => {
                if d < 0.35 { return Err("no room over the top".into()); }
                break;
            }
            Some(t) => top = top.max(t.p[1]),
        }
        d += 0.10;
    }
    let high = top - feet[1];
    if high < ask.min * u || high > ask.max * u { return Err(format!("a top {:.2} m over the feet", high / u)); }
    let d0 = dot(sub(w, feet), fwd).max(0.0);
    // the line his eyes take over it: as they are if that is high enough, else as low as needed, else lower still
    let line = |end: V3| -> Option<f32> {
        let len = hdist(feet, end);
        let way = flat(sub(end, feet));
        [eye.max(top + 0.45 * u), top + 0.70 * u, top + 0.45 * u, top + 0.30 * u].into_iter().find(|y| {
            let a = [feet[0], *y, feet[2]];
            let up = *y - eye;
            !sc.sweep(a, way, 0.12 * u, len).is_some_and(|h| h.d < len - 0.02 * u)
                && !(up > 0.0 && sc.sweep([feet[0], eye, feet[2]], [0.0, 1.0, 0.0], 0.12 * u, up).is_some_and(|h| h.d < up - 0.02 * u))
        })
    };
    // room for his body, standing with the soles at y
    let room = |p: V3, y: f32| -> bool {
        [0.44, 0.85, 1.28].iter().all(|h| !sc.sweep([p[0], y + h * u, p[2]], DOWN, 0.39 * u, 0.001).is_some_and(|x| x.d < -0.02 * u))
    };
    let mut no = String::from("too deep to pass over");
    let make = |path: [V3; 4], over: bool| {
        let long: f32 = path.windows(2).map(|p| len(sub(p[1], p[0]))).sum();
        Plan { path, high, top, over, fwd, since: Instant::now(), secs: (1.15 * long / (c.vault_speed * u)).max(0.15), long, dash: 0.0 }
    };
    if deep <= c.vault_depth * u {
        for past in [0.45, 0.60, 0.80] {
            let e = on((deep + past) * u);
            let ground = sc.sweep([e[0], top + 0.30 * u, e[2]], DOWN, 0.20 * u, 4.5 * u).filter(|g| g.d > 0.0).map(|g| g.p[1]);
            let g = match ground {
                Some(g) => g,
                None if ask.game => top - 4.5 * u,
                None => { no = "nothing to land on behind it".into(); continue }
            };
            if !room(e, g.max(top - 1.2 * u)) { no = "no room behind it".into(); continue }
            let Some(y) = line(e) else { no = "no room over the top".into(); continue };
            let f = y - eye_h;
            let end = [e[0], f.max(g + 0.04 * u), e[2]];
            let p1 = add([feet[0], f, feet[2]], mul(fwd, d0 * 0.35));
            let p2 = on((deep + 0.15) * u);
            return Ok(make([feet, p1, [p2[0], f, p2[2]], end], true));
        }
    }
    for d in [0.42, 0.36, 0.30, 0.24, 0.18, 0.12, 0.06] {
        if d > deep { continue }
        let e = on(d * u);
        // what he stands on there, not the highest thing on it (a window's frame behind its sill)
        let Some(g) = sc.sweep([e[0], top + 0.35 * u, e[2]], DOWN, 0.12 * u, 0.80 * u).filter(|g| g.d > 0.0) else { no = "no room to stand on it".into(); continue };
        let y = g.p[1] + 0.02 * u;
        if !room(e, y) { no = "no room to stand on it".into(); continue }
        let Some(l) = line(e) else { no = "no room over the top".into(); continue };
        // and his head, when he stands there
        let up = y + eye_h - l;
        if up > 0.0 && sc.sweep([e[0], l, e[2]], [0.0, 1.0, 0.0], 0.12 * u, up).is_some() { no = "no room to stand on it".into(); continue }
        let f = (l - eye_h).min(y);
        let p1 = add([feet[0], f, feet[2]], mul(fwd, d0 * 0.35));
        let mid = on(-0.02 * u);
        return Ok(make([feet, p1, [mid[0], f.max(y - 0.35 * u), mid[2]], [e[0], y, e[2]]], false));
    }
    Err(no)
}

pub enum Now {
    To(V3),
    Done(V3),
    Failed(V3),
}
impl Plan {
    /// along the ground through these places
    pub fn along(path: [V3; 4], speed: f32) -> Plan {
        let long: f32 = path.windows(2).map(|p| len(sub(p[1], p[0]))).sum();
        Plan { path, high: 0.0, top: 0.0, over: false, fwd: flat(sub(path[3], path[0])), since: Instant::now(), secs: (long / speed).max(0.05), long, dash: speed }
    }
    pub fn start(&mut self) { self.since = Instant::now(); }
    pub fn end(&self) -> V3 { self.path[3] }
    pub fn secs(&self) -> f32 { self.since.elapsed().as_secs_f32() }
    /// where the feet should be now; at the end, the speed he keeps
    pub fn now(&self, feet: V3, u: f32) -> Now {
        let t = self.secs();
        let x = (t / self.secs).min(1.0);
        // off at a good pace, and to a soft stop: a hard one swings him past the end
        let mut left = self.long * (0.8 * (x * x * x - 2.0 * x * x + x) + x * x * (3.0 - 2.0 * x));
        let mut p = self.path[3];
        for w in self.path.windows(2) {
            let d = sub(w[1], w[0]);
            let l = len(d);
            if left < l { p = add(w[0], mul(d, left / l)); break; }
            left -= l;
        }
        if x >= 1.0 {
            let off = len(sub(feet, self.path[3]));
            if self.dash > 0.0 && (off < 0.10 * u || t > self.secs + 0.12) { return Now::Done([0.0, -0.01, 0.0]); }
            if off < 0.02 * u || off < 0.10 * u && t > self.secs + 0.15 { return Now::Done(if self.over { mul(self.fwd, 1.2 * u) } else { [0.0, -0.01, 0.0] }); }
            if t > self.secs + 0.6 { return Now::Failed([0.0, -0.01, 0.0]); }
        }
        Now::To(p)
    }
}

// ---- the body's shapes: solid or not
static SOFT: Mutex<Option<(usize, [usize; 2])>> = Mutex::new(None);
/// On the physics thread. The shapes keep answering the game's questions (line checks); they only stop colliding.
pub unsafe fn solid(ctrl: usize, yes: bool) {
    let mut s = SOFT.lock().unwrap_or_else(|e| e.into_inner());
    let now: Vec<usize> = walk::bodies(ctrl);
    if s.is_some_and(|x| x.0 != ctrl || !x.1.iter().all(|b| *b == 0 || now.contains(b))) {
        // another level's body: the old one is gone and took its state along
        *s = None;
    }
    if yes == s.is_none() { return; }
    for b in &now {
        let shapes: unsafe extern "system" fn(usize, *mut usize, u32, u32) -> u32 = std::mem::transmute(rd::<usize>(rd::<usize>(*b) + 0xd0));
        let mut sh = [0usize; 4];
        let n = shapes(*b, sh.as_mut_ptr(), 4, 0) as usize;
        for x in sh.iter().take(n.min(4)).filter(|x| ok_ptr(**x)) {
            let set: unsafe extern "system" fn(usize, u32, u8) = std::mem::transmute(rd::<usize>(rd::<usize>(*x) + 0xf8));
            set(*x, 1, yes as u8); // PxShapeFlag::eSIMULATION_SHAPE
        }
    }
    *s = (!yes).then(|| (ctrl, [now.first().copied().unwrap_or(0), now.get(1).copied().unwrap_or(0)]));
}

/// What the level's scripts hear of a vault ("the player jumps over" / "onto": a level may wait for it). The game says it
/// from the animation's state, which never comes now.
#[derive(Clone, Copy, Debug)]
pub struct Say {
    pub over: bool,
    pub high: bool,
    pub long: bool,
}
/// On the game's thread, with none of the locks here held: a script may do anything at all in answer.
pub unsafe fn say(player: usize, s: Say, phases: &[u32]) {
    for p in phases {
        if s.over {
            let f: unsafe extern "system" fn(usize, u32, u32, u32) = std::mem::transmute(exe(SAY_OVER));
            f(player, *p, s.high as u32, s.long as u32);
        } else {
            let f: unsafe extern "system" fn(usize, u32, u32) = std::mem::transmute(exe(SAY_ONTO));
            f(player, *p, s.high as u32);
        }
    }
}
/// the height from which the game calls an edge high (its ph_jumpover_height_upper), game units
pub const HIGH: f32 = 1.65;

// ---- the game's own vault
/// What it decided, kept for the next frame: straight ahead, the edge's height over the feet, how far, over or onto.
#[derive(Clone, Copy, Debug)]
pub struct Wish {
    pub feet: V3,
    pub fwd: V3,
    pub high: f32,
    pub far: f32,
    pub say: Say,
    pub at: Instant,
}
static WISH: Mutex<Option<Wish>> = Mutex::new(None);
pub fn take() -> Option<Wish> { WISH.lock().unwrap_or_else(|e| e.into_inner()).take().filter(|w| w.at.elapsed().as_secs_f32() < 0.25) }

/// Around the game's decision (its result goes to the player's code from there): a yes is taken back and kept for climb.rs.
pub unsafe fn decide(ctrl: usize, game: impl FnOnce()) {
    let ours = cfg::get().vault > 0.0 && Skel::get().is_some_and(|k| walk::controller(k.entity) == Some(ctrl));
    if !ours || rd::<u8>(ctrl + 0x4f8) != 0 { return game(); }
    let act: usize = rd(ctrl + 0x68);
    if !ok_ptr(act) { return game(); }
    let (a, b, n) = (rd::<u8>(act + 0x107), rd::<u16>(act + 0x34c), rd::<u16>(ctrl + 0x49c));
    let blank: [u8; 0x44] = rd(ctrl + 0x4f8);
    game();
    let kind: u8 = rd(ctrl + 0x4f8);
    if kind == 0 { return; }
    let w = Wish { feet: rd(ctrl + 0x51c), fwd: flat(rd(ctrl + 0x510)), high: rd(ctrl + 0x508), far: rd(ctrl + 0x50c), say: Say { over: kind < 4, high: rd::<u32>(ctrl + 0x4fc) != 0, long: rd::<u32>(ctrl + 0x500) != 0 }, at: Instant::now() };
    wr(ctrl + 0x4f8, blank);
    wr(act + 0x107, a);
    wr(act + 0x34c, b);
    wr(ctrl + 0x49c, n);
    let mut q = WISH.lock().unwrap_or_else(|e| e.into_inner());
    if q.is_none_or(|x| x.at.elapsed().as_secs_f32() > 0.25) {
        log(&format!("[vault] the game wants to {} an edge {:.2} m up, {:.2} m away", if kind < 4 { "go over" } else { "climb onto" }, w.high / crate::body::units(), w.far / crate::body::units()));
        if cfg::get().log_climb > 0.0 { log(&format!("[vault] its record {w:.3?}")); }
        *q = Some(w);
    }
}
