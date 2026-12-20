//! 4 and 5 - walking speed, sprinting by itself, and the jump of RDRVR's John Marston (1.2 m high, gravity 29, off the ground
//! at once).
use crate::{body, cfg, game::*, log};
use std::sync::Mutex;
use std::time::Instant;

pub struct Jump {
    /// a jump made here is in the air: what its faster launch added to the landing (speed squared)
    excess: f32,
    /// what the game's own jump would come down with there (squared)
    own: f32,
    from_y: f32,
    up: bool,
    at: Option<Instant>,
    top: f32,
    step: Option<Instant>,
}
static JUMP: Mutex<Jump> = Mutex::new(Jump { excess: 0.0, own: 0.0, from_y: 0.0, up: false, at: None, top: 0.0, step: None });

pub struct Sprint {
    since: Option<Instant>,
    angle: f32,
    on: bool,
    /// how fast he went before it began (the game's own number)
    walk: f32,
}
static SPRINT: Mutex<Sprint> = Mutex::new(Sprint { since: None, angle: 0.0, on: false, walk: 0.0 });

/// the engine's gravity for a body, measured from his jumps
const G: f32 = 9.74;

/// The character controller of the player (a physics body with its own step).
pub unsafe fn controller(player: usize) -> Option<usize> {
    let m: usize = rd(player + 0x758);
    if !alive(m, 0x18) { return None; }
    let c: usize = rd(m + 0x10);
    alive(c, 0x520).then_some(c)
}
unsafe fn is_player(ctrl: usize) -> Option<usize> {
    let k = Skel::get()?;
    (controller(k.entity)? == ctrl).then_some(k.entity)
}
/// 2 and up: not standing on anything
pub unsafe fn air_state(ctrl: usize) -> u32 { (rd::<u32>(ctrl + 0x34) >> 8) & 0xf }

/// the factor on the game's own walking speed (walk, run, crouched, aiming: all of it goes through here)
pub unsafe fn speed(player: usize, v: f32) -> f32 {
    match Skel::get() {
        Some(k) if k.entity == player => ramp(player, v) * cfg::get().speed,
        _ => v,
    }
}

/// The sprint that comes by itself gathers speed: from the pace he had to the full one, until `auto_sprint_full` seconds
/// of holding forward. His own press on the stick is at full speed at once, as ever.
unsafe fn ramp(player: usize, v: f32) -> f32 {
    let mut s = SPRINT.lock().unwrap_or_else(|e| e.into_inner());
    let sprints = rd::<u32>(player + 0x1b80) & 0x401 == 0x401;
    if !s.on || !sprints {
        if !sprints { s.walk = v; }
        return v;
    }
    let c = cfg::get();
    let held = s.since.map_or(0.0, |t| t.elapsed().as_secs_f32());
    let t = ((held - c.auto_sprint_seconds) / (c.auto_sprint_full - c.auto_sprint_seconds).max(0.01)).clamp(0.0, 1.0);
    let out = if v <= s.walk || s.walk <= 0.0 { v } else { s.walk + (v - s.walk) * t };
    if c.log_body > 0.0 {
        static LAST: Mutex<Option<Instant>> = Mutex::new(None);
        let mut l = LAST.lock().unwrap_or_else(|e| e.into_inner());
        if l.is_none_or(|x| x.elapsed().as_secs_f32() > 0.25) { *l = Some(Instant::now()); log(&format!("[sprint] {held:.2} s forward: {:.2} -> {v:.2}, now {out:.2}", s.walk)); }
    }
    out
}

/// Before the controller works out its push: `jump` is the launch speed (0 = none), vec the wished push.
pub unsafe fn before_push(ctrl: usize, vec: usize, jump: f32) -> Option<(f32, [f32; 3])> {
    let c = cfg::get();
    let player = is_player(ctrl)?;
    // while climbing the jump button is the climb's; and standing, only a launch takes him off the ground
    if air_state(ctrl) < 2 {
        if let Some(v) = crate::climb::lift(player) { return Some((v, rd(vec))); }
    }
    if jump > 0.0 && crate::climb::busy() { return Some((0.0, rd(vec))); }
    if c.jump_height <= 0.0 { return None; }
    let mut s = JUMP.lock().unwrap_or_else(|e| e.into_inner());
    let u = body::units();
    let y: f32 = rd(player + 0x134);
    let v: [f32; 3] = rd(vec);
    if jump > 0.05 {
        let sprint = rd::<u32>(player + 0x1b80) & 0x401 == 0x401;
        let h = c.jump_height * u * if sprint { c.sprint_jump } else { 1.0 };
        let new = (2.0 * c.jump_gravity * u * h).sqrt();
        *s = Jump { excess: (new * new - jump * jump).max(0.0), own: jump * jump, from_y: y, up: true, at: Some(Instant::now()), top: y, step: None };
        log(&format!("[jump] off at {new:.2} (the game's {jump:.2})"));
        return Some((new, v));
    }
    if s.up {
        let t = s.at.map(|t| t.elapsed().as_secs_f32()).unwrap_or(9.0);
        s.top = s.top.max(y);
        let air = air_state(ctrl) >= 2;
        if (!air && t > 0.12) || t > 6.0 {
            log(&format!("[jump] down after {t:.2} s, {:.2} m high", (s.top - s.from_y) / u));
            s.up = false;
        }
    }
    None
}

/// The bodies behind the controller: two, linked, and both must be told or the link halves it. Their velocity goes
/// through PhysX's own calls: it keeps two copies, and one written straight into memory while a step runs is lost
/// (he then glides on at an old speed).
pub unsafe fn bodies(ctrl: usize) -> Vec<usize> {
    let a: usize = rd(ctrl + 0x68);
    if !ok_ptr(a) { return vec![]; }
    [0x58, 0x60].iter().map(|o| rd::<usize>(a + o)).filter(|b| ok_ptr(*b) && ok_ptr(rd(*b))).collect()
}
pub unsafe fn velocity(body: usize) -> [f32; 3] {
    let get: unsafe extern "system" fn(usize, *mut [f32; 3]) -> usize = std::mem::transmute(rd::<usize>(rd::<usize>(body) + 0x128));
    let mut v = [0.0; 3];
    get(body, &mut v);
    v
}
pub unsafe fn set_velocity(body: usize, v: [f32; 3]) {
    let set: unsafe extern "system" fn(usize, *const [f32; 3], u8) = std::mem::transmute(rd::<usize>(rd::<usize>(body) + 0x130));
    set(body, &v, 1);
}

/// After the controller's step: that jump's weight, only down to where he took off; below that it is the game's own
/// fall.
pub unsafe fn after_step(ctrl: usize) {
    let c = cfg::get();
    if c.jump_height <= 0.0 { return; }
    let mut s = JUMP.lock().unwrap_or_else(|e| e.into_inner());
    if !s.up { return; }
    let Some(player) = is_player(ctrl) else { return };
    let now = Instant::now();
    let dt = s.step.map(|t| (now - t).as_secs_f32()).unwrap_or(0.0).min(0.05);
    s.step = Some(now);
    let y: f32 = rd(player + 0x134);
    if air_state(ctrl) < 2 || y < s.from_y - 0.02 { return; }
    // what he really comes down with at the height he left: only that is the jump's, not a fall from there on
    if let Some(b) = bodies(ctrl).first() {
        let vy = velocity(*b)[1];
        if vy < 0.0 { s.excess = (vy * vy - s.own).max(0.0); }
    }
    for b in bodies(ctrl) {
        let mut v = velocity(b);
        if v.iter().all(|x| x.is_finite() && x.abs() < 60.0) {
            v[1] -= (c.jump_gravity * body::units() - G).max(0.0) * dt;
            set_velocity(b, v);
        }
    }
}

/// Another place all at once (a level, a death): what was in the air is over.
pub fn forget() {
    let mut s = JUMP.lock().unwrap_or_else(|e| e.into_inner());
    s.up = false;
    s.excess = 0.0;
}

/// Off a wall: the same arc as a jump, from where he is (its speed is the climb's to give).
pub unsafe fn launch(player: usize) {
    let y: f32 = rd(player + 0x134);
    *JUMP.lock().unwrap_or_else(|e| e.into_inner()) = Jump { excess: 0.0, own: 0.0, from_y: y, up: true, at: Some(Instant::now()), top: y, step: None };
}

/// Before the controller's step: on a landing the game judges the fall by the speed it kept at +0x1c0. Take out what the
/// jump's faster launch added, so a drop hurts exactly as it did.
pub unsafe fn before_step(ctrl: usize) {
    if rd::<u32>(ctrl + 0x258) & 1 == 0 { return; }
    let mut s = JUMP.lock().unwrap_or_else(|e| e.into_inner());
    if s.excess <= 0.0 { return; }
    if is_player(ctrl).is_none() { return; }
    let v: f32 = rd(ctrl + 0x1c0);
    if v < 0.0 {
        let n = -(v * v - s.excess).max(0.0).sqrt();
        wr(ctrl + 0x1c0, n);
        log(&format!("[jump] landing at {v:.2}, judged as {n:.2}"));
    }
    s.excess = 0.0;
}

/// Sprint by itself: the stick held forward the same way for a while, the gun not up.
pub unsafe fn before_update(player: usize) {
    let c = cfg::get();
    match Skel::get() {
        Some(k) if k.entity == player => {}
        _ => return,
    }
    let mut s = SPRINT.lock().unwrap_or_else(|e| e.into_inner());
    let off = c.auto_sprint_seconds <= 0.0;
    if off && !s.on { return; }
    let (x, y): (f32, f32) = crate::input::stick_left();
    let mag = (x * x + y * y).sqrt();
    let ang = x.atan2(y).to_degrees();
    let aiming = crate::gun::aiming();
    let crouched = rd::<u32>(player + 0x1b80) & 0x10 != 0;
    if off || mag < 0.75 || ang.abs() > c.auto_sprint_cone || aiming || crouched {
        if s.on { log(&format!("[sprint] off (stick {mag:.2} at {ang:.0} deg, aiming {aiming}, crouched {crouched})"));
            // to be taken back here: nobody else clears it
            let f: u32 = rd(player + 0x1b84);
            wr(player + 0x1b84, f & !0x400);
        }
        *s = Sprint { since: None, angle: ang, on: false, walk: s.walk };
        return;
    }
    if s.since.is_none() || (ang - s.angle).abs() > c.auto_sprint_turn {
        if s.since.is_none() || !s.on {
            s.since = Some(Instant::now());
        }
        s.angle = ang;
    }
    if s.since.unwrap().elapsed().as_secs_f32() >= c.auto_sprint_seconds {
        if !s.on { log("[sprint] on by itself"); }
        s.on = true;
        let f: u32 = rd(player + 0x1b84);
        wr(player + 0x1b84, f | 0x400);
    }
}
