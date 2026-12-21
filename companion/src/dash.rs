//! 19: the knife's dash. A swing takes him a step (1 m) forward, a thrust two, toward the nearest creature ahead when there
//! is one, until it is at the blade's reach. While it lasts and half a second longer nothing hurts him and nothing takes hold
//! of him. Then a second's rest.
//!
//! What the hand does is read from the headset's own tracking, not from the game's world: there a turn by the stick or his
//! own steps would look like a swing. In a grip pose the controller's upper end points along -z, the knuckles along -y.
use crate::{cfg, climb, damage, game::*, grabs, input, knife, ladder, log, m::*, walk};
use std::collections::VecDeque;
use std::sync::Mutex;
use std::time::Instant;

/// the real place of the point, as far from the hand as this (m)
const POINT: f32 = 0.35;
/// over how long a movement is measured (s)
const SPAN: f32 = 0.06;
/// a turn of the wrist alone is no swing: the hand itself must be this fast (m/s)
const HAND: f32 = 1.0;
/// so near a creature's body he stops (m): arm and blade do the rest
const REACH: f32 = 0.55;
/// how far from straight ahead a creature may be (cosine)
const AHEAD: f32 = 0.64;

struct S {
    /// the hand's way: when, the hand, its point
    path: VecDeque<(Instant, V3, V3)>,
    which: Option<(usize, bool)>,
    taken: Option<Instant>,
    last: Option<Instant>,
    heard: Option<Instant>,
    /// after whom he goes
    to: usize,
    /// a thrust whose pull is still to be heard
    pull: Option<Instant>,
}
static ST: Mutex<S> = Mutex::new(S { path: VecDeque::new(), which: None, taken: None, last: None, heard: None, to: 0, pull: None });
/// the pull counts so long after the thrust (s): not sooner, so the stab is heard first, and not later
const PULL: (f32, f32) = (0.3, 1.5);
fn st() -> std::sync::MutexGuard<'static, S> { ST.lock().unwrap_or_else(|e| e.into_inner()) }

/// the usual formula, for the runtime's own poses (m.rs turns the game's way round)
fn turned(q: Q, v: V3) -> V3 { unrot(q, v) }
fn flat(v: V3) -> V3 {
    let l = (v[0] * v[0] + v[2] * v[2]).sqrt();
    if l < 1e-4 { [0.0; 3] } else { [v[0] / l, 0.0, v[2] / l] }
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Move { None, Swing, Thrust }
/// What a hand with the knife just did, over the last few frames.
#[derive(Clone, Copy)]
pub struct Motion {
    pub kind: Move,
    /// m/s: the hand, the point
    pub hand: f32,
    pub point: f32,
    /// the share of the hand's way that goes along the blade, and along the knuckles
    pub along: f32,
    pub fist: f32,
}
static NOW: Mutex<Motion> = Mutex::new(Motion { kind: Move::None, hand: 0.0, point: 0.0, along: 0.0, fist: 0.0 });
/// the last swing or thrust, for a moment after it began: what the blade meets now belongs to it
static MEANT: Mutex<Option<(Move, Instant)>> = Mutex::new(None);
pub fn meant() -> Move { MEANT.lock().unwrap_or_else(|e| e.into_inner()).filter(|m| m.1.elapsed().as_secs_f32() < 0.45).map_or(Move::None, |m| m.0) }
pub fn motion() -> Motion { *NOW.lock().unwrap_or_else(|e| e.into_inner()) }

/// the hand, its point, the blade's and the knuckles' directions, where he looks, his head (all in the room)
fn pose(i: usize, down: bool) -> Option<(V3, V3, V3, V3, V3, V3)> {
    input::with(|x| {
        let (g, h) = (x.grip[i]?, x.head?);
        let q = [g.orientation.x, g.orientation.y, g.orientation.z, g.orientation.w];
        let hq = [h.orientation.x, h.orientation.y, h.orientation.z, h.orientation.w];
        let p = [g.position.x, g.position.y, g.position.z];
        let blade = turned(q, [0.0, 0.0, if down { 1.0 } else { -1.0 }]);
        Some((p, add(p, mul(blade, POINT)), blade, turned(q, [0.0, -1.0, 0.0]), flat(turned(hq, [0.0, 0.0, -1.0])), [h.position.x, h.position.y, h.position.z]))
    })
}

/// Did a dash begin after this moment?
pub fn since(t: Instant) -> bool { st().last.is_some_and(|l| l > t) }

/// Once a frame, before the knife looks at what it meets. `held`: the hand that has it, point down? `armed`: its trigger is
/// held, and only then does a cut or a thrust dash.
pub unsafe fn watch(player: usize, held: Option<(usize, bool)>, armed: bool) {
    let c = cfg::get();
    let mut none = motion();
    none.kind = Move::None;
    let Some((i, down)) = held else {
        let mut s = st();
        s.path.clear(); s.which = None; s.taken = None;
        return;
    };
    let now = Instant::now();
    let Some((hand, point, blade, knuckles, look, head)) = pose(i, down) else { return };
    let m = {
        let mut s = st();
        if s.which != Some((i, down)) {
            // (drawing it and turning it over are no swings)
            s.path.clear(); s.which = Some((i, down)); s.taken = Some(now);
        }
        s.path.push_back((now, hand, point));
        while s.path.len() > 2 && (now - s.path[1].0).as_secs_f32() >= SPAN { s.path.pop_front(); }
        let (t, h0, p0) = s.path[0];
        let dt = (now - t).as_secs_f32();
        let fresh = s.taken.is_some_and(|t| t.elapsed().as_secs_f32() < 0.25);
        if dt < SPAN * 0.6 || dt > 0.2 || fresh { *NOW.lock().unwrap_or_else(|e| e.into_inner()) = none; return; }
        let (dh, dp) = (sub(hand, h0), sub(point, p0));
        let (lh, lp) = (len(dh), len(dp));
        let (vh, vp) = (lh / dt, lp / dt);
        let way = mul(dh, 1.0 / lh.max(1e-4));
        let (along, fist) = (dot(way, blade), dot(way, knuckles));
        // drawing the arm back, or up, or out to its own side is only the beginning of one
        let out = if i == 1 { [-look[2], 0.0, look[0]] } else { [look[2], 0.0, -look[0]] };
        let winds = dot(way, look) < -0.45 || way[1] > 0.75 || dot(way, out) > 0.55 && dot(sub(h0, head), out) > 0.08;
        // (faster than an arm: the tracking jumped)
        let kind = if vp > 25.0 || winds { Move::None }
            else if vh >= c.knife_thrust_at && along > 0.75 && dot(way, look) > 0.35 && lp < lh * 1.6 { Move::Thrust }
            else if vp >= c.knife_swing_at && vh >= HAND { Move::Swing }
            else { Move::None };
        // after a thrust the hand drawn back along the blade: it comes out (once, and only for a while after it)
        let since = s.pull.map(|t| t.elapsed().as_secs_f32());
        let back = since.is_some_and(|a| a > PULL.0 && a < PULL.1) && vh >= HAND && along < -0.6;
        if back || since.is_some_and(|a| a >= PULL.1) { s.pull = None; }
        if back { knife::sound("knife_pull.wav", 1.0); }
        Motion { kind, hand: vh, point: vp, along, fist }
    };
    *NOW.lock().unwrap_or_else(|e| e.into_inner()) = m;
    if m.kind == Move::None { return; }
    {
        // (the end of a thrust is no new swing)
        let mut l = MEANT.lock().unwrap_or_else(|e| e.into_inner());
        if !(m.kind == Move::Swing && l.is_some_and(|x| x.0 == Move::Thrust && x.1.elapsed().as_secs_f32() < 0.45)) { *l = Some((m.kind, now)); }
    }
    let (hear, rested) = { let s = st(); (s.heard.is_none_or(|t| t.elapsed().as_secs_f32() >= 0.35), s.last.is_none_or(|t| t.elapsed().as_secs_f32() >= c.knife_dash_wait)) };
    if hear {
        let mut s = st();
        s.heard = Some(now);
        if m.kind == Move::Thrust { s.pull = Some(now); }
        drop(s);
        knife::heard(player, i, m.kind == Move::Thrust);
    }
    if rested && armed { go(player, m); }
}

/// may his body be moved now?
unsafe fn free(player: usize) -> Result<usize, &'static str> {
    if climb::busy() { return Err("he climbs"); }
    if ladder::rides(player) || rd::<u32>(player + 0x96c) != 0 { return Err("the game moves his body"); }
    let ctrl = walk::controller(player).ok_or("no body")?;
    if walk::air_state(ctrl) >= 2 { return Err("he is in the air"); }
    Ok(ctrl)
}
unsafe fn go(player: usize, m: Motion) {
    let c = cfg::get();
    let u = crate::body::units();
    let far = if m.kind == Move::Thrust { c.knife_dash_thrust } else { c.knife_dash };
    let what = if m.kind == Move::Thrust { "thrust" } else { "swing" };
    let how = format!("hand {:.1} m/s, point {:.1}, along the blade {:.2}, the knuckles {:.2}", m.hand, m.point, m.along, m.fist);
    if far <= 0.0 { return; }
    if let Err(e) = free(player) { log(&format!("[dash] {what} ({how}), but {e}")); return; }
    let feet: V3 = rd(player + 0x130);
    let ahead = flat(camera().fwd);
    let foe = target(player, feet, ahead, (far + REACH + 1.2) * u);
    let (way, len_) = match foe {
        Some((e, d, way)) => { log(&format!("[dash] {what} ({how}) toward {e:x}, {:.2} m away", d / u)); (way, (d - REACH * u).clamp(0.0, far * u)) }
        None => { log(&format!("[dash] {what} ({how}), nobody ahead")); (ahead, far * u) }
    };
    // as far as there is ground under his feet and nothing but creatures in his way
    let (path, len_) = ground(feet, way, len_, u);
    st().last = Some(Instant::now());
    damage::safe_for(len_ / (c.knife_dash_speed * u) + c.knife_dash_safe);
    if len_ < 0.10 * u { log("[dash] no room, or near enough"); return; }
    st().to = foe.map_or(0, |f| f.0);
    log(&format!("[dash] {:.2} m", len_ / u));
    climb::glide(path, c.knife_dash_speed * u);
}
/// The way along the ground: four places, and how far it goes.
unsafe fn ground(feet: V3, way: V3, far: f32, u: f32) -> ([V3; 4], f32) {
    let none = ([feet; 4], 0.0);
    let Some(sc) = climb::Scene::lock() else { return none };
    const STEP: f32 = 0.125;
    let (mut at, mut gone, mut all) = (feet, 0.0, vec![feet]);
    while gone < far - 0.02 * u {
        let step = (far - gone).min(STEP * u);
        let next = add(at, mul(way, step));
        // nothing solid before his body
        if [0.55, 1.0, 1.4].iter().any(|h| sc.sweep(add(at, [0.0, h * u, 0.0]), way, 0.28 * u, (STEP + 0.12) * u).is_some_and(|x| x.d > 0.0 || x.d < -0.10 * u)) { break; }
        let Some(g) = sc.sweep([next[0], at[1] + 0.75 * u, next[2]], [0.0, -1.0, 0.0], 0.15 * u, 1.6 * u).filter(|g| g.d > 0.0) else { break };
        if g.p[1] - at[1] > 0.35 * u { break; }
        at = [next[0], g.p[1], next[2]];
        gone += step;
        all.push(at);
    }
    let up = [0.0, 0.03 * u, 0.0];
    let pick = |t: f32| { let x = t * (all.len() - 1) as f32; let i = (x as usize).min(all.len() - 1); let j = (i + 1).min(all.len() - 1); add(add(all[i], mul(sub(all[j], all[i]), x - i as f32)), up) };
    ([feet, pick(1.0 / 3.0), pick(2.0 / 3.0), pick(1.0)], gone)
}
/// The creature that is meant: alive, ahead of him, the nearest (one off to the side counts as farther).
unsafe fn target(player: usize, feet: V3, ahead: V3, far: f32) -> Option<(usize, f32, V3)> {
    let mut best: Option<(f32, usize, f32, V3)> = None;
    for e in grabs::near(feet, far + 3.0 * crate::body::units()) {
        if e == player || grabs::health(e) <= 0.0 { continue; }
        let Some((d, way)) = to_it(e, feet) else { continue };
        let cos = dot(way, ahead);
        if d > far || cos < AHEAD && d > 0.8 * crate::body::units() { continue; }
        let w = d * (2.0 - cos);
        if best.is_none_or(|b| w < b.0) { best = Some((w, e, d, way)); }
    }
    best.map(|b| (b.1, b.2, b.3))
}
/// how far its body is over the ground (its nearest bone between his knees and his head), and which way
unsafe fn to_it(e: usize, feet: V3) -> Option<(f32, V3)> {
    let u = crate::body::units();
    let near = grabs::bones(e).into_iter().filter(|p| p[1] > feet[1] - 0.3 * u && p[1] < feet[1] + 2.2 * u)
        .map(|p| { let d = sub(p, feet); ((d[0] * d[0] + d[2] * d[2]).sqrt(), d) }).min_by(|a, b| a.0.total_cmp(&b.0))?;
    Some((near.0, flat(near.1)))
}

/// Once a frame: whom he goes after has come nearer by itself?
pub unsafe fn before_update(player: usize) {
    let to = st().to;
    if to == 0 { return; }
    if !climb::gliding() { st().to = 0; return; }
    if !grabs::is_one(to) || !Skel::get().is_some_and(|k| k.entity == player) { return; }
    if to_it(to, rd(player + 0x130)).is_some_and(|x| x.0 < REACH * crate::body::units()) {
        log("[dash] near enough");
        climb::glide_ends();
        st().to = 0;
    }
}
