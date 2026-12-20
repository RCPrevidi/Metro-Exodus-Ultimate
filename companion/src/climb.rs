//! 2 - climbing, with the rules of RDRVR (its climb.cpp): an empty hand gripping a surface holds it and the body moves
//! opposite the hand; the newest grab leads; the jump while holding climbs over a ledge within reach, else kicks up the wall.
//! Holding an edge and pulling past it takes him over it (vault.rs), as does the game's own vault: the body alone moves.
use crate::{cfg, game::*, ladder, log, m::*, vault, vault::{Ask, Plan}, walk};
use std::sync::Mutex;
use std::time::Instant;

// ---- the world: the mod's own sphere sweep through the game's physics scene
/// What a hand can feel: the collision groups the mod stops a hand at (its hands.collision.groups: 0, 1, 3, 4, 8, 10, 17,
/// 21) without 4, the characters. So a wall that stops the hand is also a hold.
const GROUPS: u32 = 0x22_051b & !0x10;
#[repr(C)]
struct Filter {
    groups: u32,
    moving: u8,
    fixed: u8,
    _p: u16,
    skip: usize,
    ctx: usize,
    f18: u8,
    f19: u8,
    _q: [u8; 6],
}
#[derive(Clone, Copy, Debug)]
pub struct Hit {
    pub p: V3,
    pub n: V3,
    /// along the sweep; negative = it began inside, by that much
    pub d: f32,
    pub group: u32,
    pub actor: usize,
}
/// (group 4 with 1 in the bits above: his own body)
const HIMSELF: usize = 1;
pub struct Scene(usize);
impl Scene {
    pub unsafe fn lock() -> Option<Scene> {
        let s: usize = rd(exe(SCENE));
        if !ok_ptr(s) { return None; }
        let f: unsafe extern "system" fn(usize, usize, u32) = std::mem::transmute(rd::<usize>(rd::<usize>(s) + 0x320));
        f(s, 0, 0);
        Some(Scene(s))
    }
    /// a ball of radius r from `from` along `dir` (unit) for `len`
    pub unsafe fn sweep(&self, from: V3, dir: V3, r: f32, len: f32) -> Option<Hit> { self.cast(from, dir, r, len, 0) }
    /// how big one object is, through a point on it: the longest of three straight lines
    unsafe fn size(&self, h: &Hit, u: f32) -> f32 {
        let inside = sub(h.p, mul(h.n, 0.03 * u));
        (0..3).map(|a| {
            let mut s = 0.0;
            for sign in [1.0, -1.0] {
                let mut d = [0.0; 3];
                d[a] = sign;
                let far = 1.2 * u;
                if let Some(x) = self.cast(add(inside, mul(d, far)), mul(d, -1.0), 0.02 * u, far, h.actor) { s += if x.d <= 0.0 { far } else { far - x.d }; }
            }
            s
        }).fold(0.0, f32::max)
    }
    /// How far the face goes on round the point, without a gap: the longer of across and up. A wall made of triangles is
    /// hollow: the lines of `size` begin inside it, meet nothing and call it small.
    unsafe fn face(&self, h: &Hit, u: f32) -> f32 {
        let side = if h.n[1].abs() > 0.95 { [1.0, 0.0, 0.0] } else { flat([h.n[2], 0.0, -h.n[0]]) };
        let up = [h.n[1] * side[2] - h.n[2] * side[1], h.n[2] * side[0] - h.n[0] * side[2], h.n[0] * side[1] - h.n[1] * side[0]];
        [side, up].iter().map(|d| {
            let mut s = 0.0;
            for sign in [1.0, -1.0] {
                for k in 1..=12 {
                    let p = add(add(h.p, mul(h.n, 0.10 * u)), mul(*d, sign * 0.10 * k as f32 * u));
                    if self.cast(p, mul(h.n, -1.0), 0.02 * u, 0.20 * u, h.actor).is_none() { break }
                    s += 0.10 * u;
                }
            }
            s
        }).fold(0.0, f32::max)
    }
    /// `only`: nothing but this object (0 = everything)
    unsafe fn cast(&self, from: V3, dir: V3, r: f32, len: f32, only: usize) -> Option<Hit> { self.among(GROUPS, from, dir, r, len, only) }
    /// somebody (true) or a thing on the way of a blade
    pub unsafe fn meets(&self, from: V3, dir: V3, r: f32, len: f32) -> Option<(Hit, bool)> {
        self.among(0x10, from, dir, r, len, HIMSELF).map(|h| (h, true)).or_else(|| self.cast(from, dir, r, len, 0).map(|h| (h, false)))
    }
    /// `only`: 0 = everything, HIMSELF = everybody but the player, else nothing but this object
    unsafe fn among(&self, groups: u32, from: V3, dir: V3, r: f32, len: f32, only: usize) -> Option<Hit> {
        unsafe extern "system" fn others(_shape: usize, actor: usize, group: u32, only: usize) -> u8 { if only == HIMSELF { (group == 36) as u8 } else { (actor != only) as u8 } }
        let f: unsafe extern "system" fn(*const usize, *mut u8, *const V3, f32, *const V3, f32, *const Filter) -> usize =
            std::mem::transmute(modv(SWEEP));
        let flt = Filter { groups, moving: 1, fixed: 1, _p: 0, skip: if only != 0 { others as *const () as usize } else { 0 }, ctx: only, f18: 0, f19: 0, _q: [0; 6] };
        let mut out = [0u64; 12];
        f(&self.0, out.as_mut_ptr() as *mut u8, &from, r, &dir, len.max(0.001), &flt);
        let a = out.as_ptr() as usize;
        (rd::<u8>(a) != 0).then(|| Hit { p: rd(a + 8), n: rd(a + 0x14), d: rd(a + 0x20), group: rd(a + 0x24), actor: rd(a + 0x38) })
    }
}
impl Drop for Scene {
    fn drop(&mut self) {
        unsafe {
            let f: unsafe extern "system" fn(usize) = std::mem::transmute(rd::<usize>(rd::<usize>(self.0) + 0x328));
            f(self.0);
        }
    }
}

#[derive(Clone, Copy)]
struct Hold {
    /// where the hand is kept: the controller's place in the world at the grab
    at: V3,
    /// the surface under the palm
    hit: Hit,
    id: u64,
    /// on a ladder: the grip alone keeps it
    ladder: bool,
}
/// the hand at the grab, as the headset saw it (metres): where it was and the way to him
#[derive(Clone, Copy)]
struct Pull {
    hand: V3,
    to_him: V3,
}
struct S {
    grip: [bool; 2],
    hold: [Option<Hold>; 2],
    lead: usize,
    /// this press can still become a grab
    press: [Option<Instant>; 2],
    jump: bool,
    eaten: bool,
    over: Option<Plan>,
    /// what the scripts are told about it, and how far that is
    say: Option<(vault::Say, u32)>,
    pull: [Option<Pull>; 2],
    /// the hands left on the edge while he goes over it (only to look at)
    rest: [Option<Hold>; 2],
    /// why the last pull was no way over, told once
    told: String,
    kick: Option<(Instant, V3)>,
    /// where the body is going (the feet), when climbing
    target: Option<V3>,
    vel: V3,
    sent: [V3; 2],
    /// for the character object, once its own update is done
    give: Option<V3>,
    stands: bool,
    n: u64,
    /// where he stood in the last frame, and when
    was: Option<(V3, Instant)>,
}
static ST: Mutex<S> = Mutex::new(S {
    grip: [false; 2], hold: [None; 2], lead: 0, press: [None; 2], jump: false, eaten: false, over: None, say: None, pull: [None; 2], rest: [None; 2], told: String::new(), kick: None, target: None, vel: [0.0; 3], sent: [[0.0; 3]; 2], stands: false, give: None, n: 0, was: None,
});

/// the mod's hands: (pose the hand is drawn at, the controller's own pose, free)
pub unsafe fn hand(i: usize) -> Option<(V3, Q, V3, bool)> {
    let s: usize = rd(modv(HANDS));
    if !ok_ptr(s) { return None; }
    let r = s + 0xcf8 + i * 0xb0;
    if rd::<u8>(r + 0x480) == 0 { return None; }
    let (p, q, raw): (V3, Q, V3) = (rd(r + 0x4a0), rd(r + 0x4ac), rd(r + 0x4bc));
    (fin(p) && fin(raw)).then_some((p, q, raw, rd::<u8>(r + 0x528) == 0 && rd::<u8>(r + 0x529) == 2))
}
unsafe fn origin() -> Option<V3> {
    let s: usize = rd(modv(HANDS));
    (ok_ptr(s) && rd::<u8>(s + 0x1514) != 0).then(|| rd(s + 0x14f8))
}
fn flat(v: V3) -> V3 {
    let l = (v[0] * v[0] + v[2] * v[2]).sqrt();
    if l < 1e-4 { [0.0; 3] } else { [v[0] / l, 0.0, v[2] / l] }
}

/// how far a hand has been pulled since its grab, down and toward him (metres)
fn pulled(i: usize, p: &Pull) -> Option<f32> {
    let g = tracked(i)?.0;
    let d = sub(g, p.hand);
    Some((-d[1]).max(0.0) + dot([d[0], 0.0, d[2]], p.to_him).max(0.0))
}
/// a controller and the head, as the headset sees them
pub fn tracked(i: usize) -> Option<(V3, V3)> {
    crate::input::with(|x| {
        let (g, h) = (x.grip[i].or(x.aim[i])?.position, x.head?.position);
        Some(([g.x, g.y, g.z], [h.x, h.y, h.z]))
    })
}

/// Once a frame before the player's own update.
pub unsafe fn before_update(player: usize) {
    step(player);
    let (what, n) = {
        let mut s = ST.lock().unwrap_or_else(|e| e.into_inner());
        match s.say {
            // begun: 1, the next frame 2 and 3 as it goes on, 4 when he is there
            Some((w, n)) => {
                let over = s.over.is_some();
                let now: &[u32] = match n { 0 => &[1], 1 => &[2], 2 => &[3], _ if !over => &[4], _ => &[] };
                s.say = if n > 2 && !over { None } else { Some((w, (n + 1).min(3))) };
                (w, now)
            }
            None => return,
        }
    };
    vault::say(player, what, n);
}
unsafe fn step(player: usize) {
    let c = cfg::get();
    let Some(k) = Skel::get() else { return };
    if k.entity != player { return; }
    let mut s = ST.lock().unwrap_or_else(|e| e.into_inner());
    let s = &mut *s;
    s.n += 1;
    let u = crate::body::units();
    let feet: V3 = rd(player + 0x130);
    // somewhere else all at once, or after a pause: a level or a death. A hand still closed holds nothing there, or it
    // would pull him toward the old place.
    if s.was.is_some_and(|(p, t)| len(sub(feet, p)) > 4.0 * u || t.elapsed().as_secs_f32() > 1.0) {
        if s.target.is_some() { log("[climb] another place: let go"); }
        s.hold = [None; 2]; s.rest = [None; 2]; s.press = [None; 2]; s.pull = [None; 2];
        (s.over, s.say, s.kick, s.target, s.give) = (None, None, None, None, None);
        (s.vel, s.sent) = ([0.0; 3], [[0.0; 3]; 2]);
        walk::forget();
    }
    s.was = Some((feet, Instant::now()));
    let wish: u32 = rd(player + 0x1b84);
    let jump = wish & 0x40 != 0;
    let pressed = jump && !s.jump;
    s.jump = jump;
    // a press that was the climb's is not the game's jump as well
    if !jump { s.eaten = false; }
    if s.hold.iter().any(|h| h.is_some()) || s.over.is_some() || s.kick.is_some() { s.eaten = jump; }
    if s.eaten { wr(player + 0x1b84, wish & !0x40); }
    let Some(eye) = origin() else { return };
    if c.log_climb > 1.0 && s.target.is_some() {
        log(&format!("[climb] eye {:.3?} feet {:.3?} target {:.3?} lead {} raw {:.3?} {:.3?} at {:.3?} {:.3?}", eye, feet, s.target, s.lead, hand(0).map(|h| h.2), hand(1).map(|h| h.2), s.hold[0].map(|h| h.at), s.hold[1].map(|h| h.at)));
    }
    let fwd = flat(camera().fwd);
    let (sq, tr) = crate::input::with(|i| (i.squeeze, i.trigger));
    // on a ladder by the game's own way his hands are the game's
    let rides = ladder::rides(player);
    let mut scene = None;
    for i in 0..2 {
        let was = s.grip[i];
        // with climbing off no hand takes hold; vaulting goes on
        // grip and trigger together: the grip alone is for things he wants to pick up
        let on = if was { 0.35 } else { 0.6 };
        let lad = if s.hold[i].is_none() && sq[i] > on { hand(i).and_then(|(p, q, _, _)| ladder::at(add(p, mul(unrot(q, [0.0, 0.0, 1.0]), 0.08 * u)), eye)) } else { None };
        // but a ladder is nothing to pick up: there the grip alone will do, the trigger makes no difference
        let alone = c.climb_trigger <= 0.0 || lad.is_some() || s.hold[i].is_some_and(|h| h.ladder);
        s.grip[i] = c.climb > 0.0 && !rides && !crate::knife::holds(i) && sq[i] > on && (alone || tr[i] > on);
        // a hand left on the edge comes along once it is let go or he is past it
        if let (Some(h), Some((_, _, raw, _))) = (s.rest[i], hand(i)) {
            if !s.grip[i] || s.over.is_none() || len(sub(raw, h.at)) > 0.40 * u { s.rest[i] = None; }
        }
        if !s.grip[i] {
            s.press[i] = None;
            if s.hold[i].take().is_some() {
                let o = 1 - i;
                if s.hold[o].is_some() {
                    if s.lead == i {
                        s.lead = o;
                        // the other hand takes over where things are
                        if let Some((_, _, raw, _)) = hand(o) { s.hold[o].as_mut().unwrap().at = raw; }
                    }
                } else {
                    log("[climb] let go");
                    s.target = None;
                }
            }
            continue;
        }
        let Some((p, q, raw, free)) = hand(i) else { continue };
        if !was { s.press[i] = Some(Instant::now()); }
        let Some(t) = s.press[i] else { continue };
        let ms = t.elapsed().as_secs_f32();
        if ms > 0.30 { s.press[i] = None; continue }
        // the mod goes first: its holsters, props and parts take the grip within a frame or two
        if ms < 0.03 || s.hold[i].is_some() { continue }
        if !free {
            if c.log_climb > 0.0 { log(&format!("[climb] {} hand is not free", ["left", "right"][i])); }
            s.press[i] = None;
            continue;
        }
        // in front of him, not at his own body
        let d = sub(p, eye);
        if dot(d, fwd) < 0.12 * u && d[1] < 0.15 * u { continue }
        if scene.is_none() { scene = Scene::lock(); }
        let Some(sc) = scene.as_ref() else { continue };
        // the palm: a little ahead of the wrist, along the hand
        let along = unrot(q, [0.0, 0.0, 1.0]);
        let palm = add(p, mul(along, 0.08 * u));
        let r = 0.07 * u;
        let reach = c.climb_reach * u;
        // a ladder's rungs need no feeling for; over its upper end it is the edge there, felt for as ever
        if let Some(mut l) = lad.filter(|l| l.rungs) {
            if s.over.is_some() { continue }
            // the hand lands on the rung that is nearest: felt for from above and from below, in the ladder's own plane
            let rung = [(0.28, -1.0), (-0.28, 1.0)].iter().filter_map(|(y, way)| {
                sc.sweep(add(l.p, [0.0, y * u, 0.0]), [0.0, *way, 0.0], 0.02 * u, 0.56 * u).filter(|h| h.d > 0.0).map(|h| h.p[1] - l.p[1])
            }).min_by(|a, b| a.abs().total_cmp(&b.abs()));
            if c.log_climb > 0.0 { log(&format!("[climb] the nearest rung is {:.2?} m over the hand", rung.map(|r| r / u))); }
            if let Some(r) = rung { l.p[1] += r; }
            s.press[i] = None;
            s.kick = None;
            s.told.clear();
            s.pull[i] = tracked(i).map(|(g, h)| Pull { hand: g, to_him: flat(sub(h, g)) });
            s.hold[i] = Some(Hold { at: raw, hit: Hit { p: l.p, n: l.n, d: 0.0, group: 0, actor: 0 }, id: s.n, ladder: true });
            s.lead = i;
            if c.climb_pulse > 0.0 { crate::input::pulse(i, c.climb_pulse, 40); }
            log(&format!("[climb] {} hand holds a ladder at {:.2?} ({:.2} m from the palm)", ["left", "right"][i], l.p, len(sub(l.p, palm)) / u));
            continue;
        }
        // first the face he sees at his palm, from the eyes: a palm pushed through a thin wall touches nothing itself
        let v = sub(palm, eye);
        let l = len(v);
        let mut best = sc.sweep(eye, mul(v, 1.0 / l.max(1e-3)), 0.01 * u, l + 0.03 * u).filter(|x| x.d > 0.15 * u && l - x.d < 0.35 * u).map(|x| Hit { d: x.d - l, ..x });
        let seen = best.is_some();
        for dir in [along, [0.0, -1.0, 0.0], unrot(q, [1.0, 0.0, 0.0]), unrot(q, [-1.0, 0.0, 0.0]), unrot(q, [0.0, -1.0, 0.0])] {
            if let Some(h) = sc.sweep(palm, dir, r, reach) {
                if !seen && best.is_none_or(|b| h.d < b.d) { best = Some(if h.d <= 0.0 { Hit { p: palm, ..h } } else { h }); }
            }
        }
        let Some(h) = best else {
            if c.log_climb > 0.0 && ms < 0.06 { log(&format!("[climb] {} hand finds nothing: palm {:.2?}, eye {:.2?}, along {:.2?}", ["left", "right"][i], palm, eye, along)); }
            continue;
        };
        s.press[i] = None;
        // not the level itself: a crate, a bottle, a chair is no hold
        if h.group != 0 && lad.is_none() {
            let mut z = sc.size(&h, u) / u;
            if z < c.climb_min_size { z = z.max(sc.face(&h, u) / u); }
            if z < c.climb_min_size {
                if c.log_climb > 0.0 { log(&format!("[climb] {} hand at something only {z:.2} m big (group {}): not a hold", ["left", "right"][i], h.group)); }
                continue;
            }
        }
        // on the way over an edge a grab does not stop him half way
        if s.over.is_some() { continue }
        s.kick = None;
        s.told.clear();
        s.pull[i] = tracked(i).map(|(g, h)| Pull { hand: g, to_him: flat(sub(h, g)) });
        s.hold[i] = Some(Hold { at: raw, hit: h, id: s.n, ladder: lad.is_some() });
        s.lead = i;
        if c.climb_pulse > 0.0 { crate::input::pulse(i, c.climb_pulse, 40); }
        log(&format!("[climb] {} hand holds at {:.2?} ({:.2} m from the palm, facing {:.2?}, group {})", ["left", "right"][i], h.p, h.d / u, h.n, h.group));
    }
    for i in 0..2 {
        if i == s.lead || s.hold[i].is_none() || s.hold[s.lead].is_none() { continue }
        if let (Some(h), Some((_, _, raw, _))) = (s.hold[i], hand(i)) {
            if len(sub(raw, h.at)) > 0.45 * u { s.hold[i] = None; log("[climb] the other hand is too far from its hold: let go"); }
        }
    }
    let holding = s.hold.iter().any(|h| h.is_some());
    if holding && s.over.is_none() {
        let h = s.hold[s.lead].unwrap();
        if let Some((_, _, raw, _)) = hand(s.lead) {
            // the hand where it was taken: the feet under an eye that far from it
            let off = sub(raw, eye);
            let e = [h.at[0] - off[0], h.at[1] - off[1], h.at[2] - off[2]];
            let eye_h = eye_over_feet(eye, feet, s);
            let mut t = [e[0], e[1] - eye_h, e[2]];
            // Clear of what is beside him: his body touching it, the physics slides him up its face whatever he is told
            // (measured: 0.74 m for a pull of 0.30). His body is 0.39 m round.
            if scene.is_none() { scene = Scene::lock(); }
            if let Some(sc) = scene.as_ref() {
                for _ in 0..2 {
                    for y in [0.45, 0.9, 1.35] {
                        let r = c.climb_clear * u;
                        if let Some(x) = sc.sweep([t[0], feet[1] + y * u, t[2]], [0.0, -1.0, 0.0], r, 0.001) {
                            let out = flat(x.n);
                            if x.d < 0.0 && x.n[1].abs() < 0.7 { t = add(t, mul(out, (-x.d).min(0.15 * u))); }
                        }
                    }
                }
            }
            s.target = Some(t);
        }
        // toward the wall: from him to the held point, against the face he holds, where he looks
        let on_top = h.hit.n[1] > 0.6;
        let to = flat(sub(h.hit.p, feet));
        let face = if h.hit.n[1].abs() < 0.5 { flat(mul(h.hit.n, -1.0)) } else { [0.0; 3] };
        let pull = s.pull[s.lead].and_then(|p| pulled(s.lead, &p)).unwrap_or(0.0);
        // (looking for the way over costs two dozen line checks: every sixth frame will do)
        let by_pull = s.n % 6 == 0 && c.vault > 0.0 && c.vault_pull > 0.0 && pull >= c.vault_pull && eye[1] > h.hit.p[1] + 0.20 * u;
        if pressed || by_pull {
            if scene.is_none() { scene = Scene::lock(); }
            let ways = if on_top { [to, fwd, face] } else { [face, to, fwd] };
            let mut f = [0.0; 3];
            let mut got: Result<Plan, String> = Err("no scene".into());
            if let Some(sc) = scene.as_ref() {
                let eye_h = eye_over_feet(eye, feet, s);
                for w in ways.into_iter().filter(|w| *w != [0.0; 3]) {
                    if f == [0.0; 3] { f = w; }
                    // a hand on a top holds the edge itself: its face is found just under the hand, from him
                    let y = h.hit.p[1] - 0.08 * u;
                    let face = if on_top { sc.sweep([feet[0], y, feet[2]], w, 0.04 * u, 1.5 * u).filter(|x| x.d > 0.0).map(|x| x.p) } else { None };
                    let at = if on_top { face.or(Some(sub(h.hit.p, mul(w, 0.10 * u)))) } else { Some(h.hit.p) };
                    let x = vault::plan(sc, feet, eye_h, w, at, Ask { min: c.climb_over_min, max: c.climb_over_max, game: false, hint: None }, u);
                    // by the pull: only the edge that is in the hand
                    let x = x.and_then(|p| if pressed || (p.top - h.hit.p[1]).abs() < 0.30 * u { Ok(p) } else { Err("the hand is not on its edge".into()) });
                    let good = x.is_ok();
                    if good || got.is_err() { got = x; }
                    if good { f = w; break; }
                }
            }
            match got {
                Ok(p) => {
                    log(&format!("[vault] {} the edge, {:.2} m over the feet ({})", if p.over { "over" } else { "onto" }, p.high / u, if pressed { "jump".to_string() } else { format!("pulled {pull:.2} m") }));
                    s.rest = s.hold;
                    begin(s, p);
                }
                Err(e) if !pressed => {
                    // told once per kind of reason, not for every number in it
                    let kind = |t: &str| t.chars().filter(|c| c.is_alphabetic()).collect::<String>();
                    if kind(&s.told) != kind(&e) { log(&format!("[vault] pulled {pull:.2} m, but: {e}")); s.told = e; }
                }
                Err(e) => {
                    if f == [0.0; 3] { f = fwd; }
                    let vy = (2.0 * c.jump_gravity * u * c.wall_kick_height * u).sqrt();
                    log(&format!("[climb] wall kick at {vy:.1} ({e})"));
                    s.hold = [None; 2];
                    s.target = None;
                    s.kick = Some((Instant::now(), f));
                    s.vel = [0.0; 3]; // the launch is the speed now, not the swing
                    s.give = Some([0.0, vy, 0.0]);
                    walk::launch(player);
                }
            }
        }
    }
    // a kick in flight: a top that comes within reach is climbed
    if let Some((t, f)) = s.kick {
        if t.elapsed().as_secs_f32() > 1.3 { s.kick = None; }
        else if t.elapsed().as_secs_f32() > 0.05 {
            if scene.is_none() { scene = Scene::lock(); }
            let eye_h = eye_over_feet(eye, feet, s);
            if let Some(Ok(p)) = scene.as_ref().map(|sc| vault::plan(sc, feet, eye_h, f, None, Ask { min: c.climb_over_min, max: c.climb_over_max, game: false, hint: None }, u)) {
                log(&format!("[vault] the kick reaches an edge, {:.2} m over the feet", p.high / u));
                begin(s, p);
            }
        }
    }
    // the game's own vault, run against an edge and jump: the one in vault.rs instead
    if let Some(w) = vault::take() {
        if s.over.is_none() && s.hold.iter().all(|h| h.is_none()) {
            if scene.is_none() { scene = Scene::lock(); }
            if let Some(sc) = scene.as_ref() {
                let eye_h = eye_over_feet(eye, feet, s);
                let way = if w.fwd == [0.0; 3] { fwd } else { w.fwd };
                let ask = |hint| Ask { min: 0.25, max: c.climb_over_max.max(w.high / u + 0.2), game: true, hint };
                // its own edge first (it counts the way from his body's side), then whatever is ahead
                let at = add(feet, mul(way, w.far + 0.39 * u));
                let high = w.feet[1] + w.high - feet[1];
                let p = vault::plan(sc, feet, eye_h, way, Some(at), ask(Some(high)), u)
                    .or_else(|e| vault::plan(sc, feet, eye_h, way, None, ask(Some(high)), u).map_err(|f| format!("{e}; {f}")))
                    .or_else(|e| vault::plan(sc, feet, eye_h, way, None, ask(None), u).map_err(|f| format!("{e}; {f}")));
                match p {
                    Ok(p) => {
                        log(&format!("[vault] {} the edge, {:.2} m over the feet (the game's)", if p.over { "over" } else { "onto" }, p.high / u));
                        begin(s, p);
                        s.say = Some((w.say, 0));
                        s.eaten = jump;
                    }
                    Err(e) => log(&format!("[vault] the game's vault, but no way found: {e}")),
                }
            }
        }
    }
    if let Some(p) = s.over {
        match p.now(feet, u) {
            vault::Now::To(t) => s.target = Some(t),
            vault::Now::Done(v) => {
                log(&format!("[{}] done in {:.2} s", if p.dash > 0.0 { "dash" } else { "vault" }, p.secs()));
                s.over = None; s.target = None; s.vel = v;
            }
            vault::Now::Failed(v) => {
                log(&format!("[vault] something kept him {:.2} m from its end: let go", len(sub(feet, p.end())) / u));
                s.over = None; s.target = None; s.vel = v;
            }
        }
    }
}
fn begin(s: &mut S, mut p: Plan) {
    p.start();
    s.hold = [None; 2];
    s.kick = None;
    s.over = Some(p);
    s.say = Some((vault::Say { over: p.over, high: p.high > vault::HIGH, long: false }, 0));
}
/// The knife's dash: his feet through these places, his body in nobody's way. False: he is busy with something else.
pub fn glide(path: [V3; 4], speed: f32) -> bool {
    let mut s = ST.lock().unwrap_or_else(|e| e.into_inner());
    if s.hold.iter().any(|h| h.is_some()) || s.over.is_some() || s.kick.is_some() { return false; }
    s.over = Some(Plan::along(path, speed));
    s.say = None;
    true
}
/// (he is near enough)
pub fn glide_ends() {
    let mut s = ST.lock().unwrap_or_else(|e| e.into_inner());
    if s.over.is_some_and(|p| p.dash > 0.0) { s.over = None; s.target = None; s.vel = [0.0, -0.01, 0.0]; }
}
/// how long yet (None: no dash)
pub fn gliding() -> bool { ST.lock().unwrap_or_else(|e| e.into_inner()).over.is_some_and(|p| p.dash > 0.0) }
/// the eye over the feet: what his head does, not the lag between the two records while he moves
unsafe fn eye_over_feet(eye: V3, feet: V3, s: &mut S) -> f32 {
    let h = crate::input::with(|i| i.head).map(|h| h.position.y * crate::body::units());
    static H0: Mutex<Option<(f32, f32)>> = Mutex::new(None);
    let mut h0 = H0.lock().unwrap_or_else(|e| e.into_inner());
    if s.target.is_none() || h0.is_none() { *h0 = Some((h.unwrap_or(0.0), eye[1] - feet[1])); }
    let (hy, e) = h0.unwrap();
    e + h.unwrap_or(hy) - hy
}

/// After the controller's step: while climbing, the speed that takes the body to its place. `give` hands it over.
pub unsafe fn after_step(ctrl: usize, dt: f32) {
    let mut s = ST.lock().unwrap_or_else(|e| e.into_inner());
    let Some(k) = Skel::get() else { return };
    if walk::controller(k.entity) != Some(ctrl) { return; }
    s.stands = walk::air_state(ctrl) < 2;
    vault::solid(ctrl, s.over.is_none());
    let u = crate::body::units();
    let Some(t) = s.target else {
        s.sent = [[0.0; 3]; 2];
        if s.vel != [0.0; 3] {
            // let go: what he had, no more than a swing
            let l = len(s.vel);
            let v = if l > 3.0 * u { mul(s.vel, 3.0 * u / l) } else { s.vel };
            s.vel = [0.0; 3];
            s.give = Some(v);
        }
        return;
    };
    let p: V3 = rd(k.entity + 0x130);
    // his recorded place is two steps behind what the body was told (measured): count those in
    let dt = dt.clamp(0.004, 0.05);
    let d = sub(t, add(p, mul(add(s.sent[0], s.sent[1]), dt)));
    let mut v = mul(d, 0.7 / dt);
    // on a planned way he keeps up with it
    let top = if let Some(p) = s.over { if p.dash > 0.0 { p.dash * 2.0 } else { cfg::get().vault_speed * 2.5 * u } } else { cfg::get().climb_speed * u };
    let l = len(v);
    if l > top { v = mul(v, top / l); }
    s.vel = v;
    s.sent = [v, s.sent[0]];
    if cfg::get().log_climb > 1.0 {
        let got: Vec<f32> = walk::bodies(ctrl).iter().map(|b| walk::velocity(*b)[1]).collect();
        log(&format!("[climb] step dt {dt:.4} y {:.4} target {:.4} asks {:.3} had {:.3?} state {:x}", p[1], t[1], v[1], got, rd::<u32>(ctrl + 0x34)));
    }
    // and what gravity takes in the step
    let v = [v[0], v[1] + 9.74 * dt, v[2]];
    s.give = Some(v);
    // no fall is building up
    wr(ctrl + 0x1c0, 0.0f32);
}
/// the launch that takes him off the ground when the climb pulls him up
pub unsafe fn lift(player: usize) -> Option<f32> {
    let s = ST.lock().unwrap_or_else(|e| e.into_inner());
    // in the middle of a step the controller always looks like standing: what counts is the end of the last one
    if !s.stands { return None; }
    let t = s.target?;
    let up = t[1] - rd::<f32>(player + 0x134);
    let u = crate::body::units();
    if s.over.is_some() { return Some(0.6 * u); }
    (up > 0.015 * u).then(|| (up * 12.0).clamp(0.6 * u, cfg::get().climb_speed * u))
}
/// After the character object's own update, the last word before the physics step (its "override speed" would undo
/// anything given earlier).
pub unsafe fn after_character(act: usize) {
    let mut s = ST.lock().unwrap_or_else(|e| e.into_inner());
    if s.give.is_none() { return; }
    let Some(k) = Skel::get() else { return };
    let Some(ctrl) = walk::controller(k.entity) else { return };
    if rd::<usize>(ctrl + 0x68) != act { return; }
    let v = s.give.take().unwrap();
    for b in walk::bodies(ctrl) { walk::set_velocity(b, v); }
}
pub struct Held {
    pub p: V3,
    pub n: V3,
    pub id: u64,
}
/// the surface a hand holds
pub fn hold(i: usize) -> Option<Held> {
    let s = ST.lock().unwrap_or_else(|e| e.into_inner());
    s.hold[i].or(s.rest[i]).map(|h| Held { p: h.hit.p, n: h.hit.n, id: h.id })
}
pub fn busy() -> bool {
    let s = ST.lock().unwrap_or_else(|e| e.into_inner());
    s.hold.iter().any(|h| h.is_some()) || s.over.is_some() || s.kick.is_some() || s.eaten
}
