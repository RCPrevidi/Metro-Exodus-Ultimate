use crate::{cfg, climb, damage, dash, game::*, grabs, gun, gun::P7, input, log, m::*};
use std::cell::Cell;
use std::sync::Mutex;
use std::time::Instant;

pub(crate) const TABLE: usize = 0xc42878;
pub(crate) const RECORD: usize = TABLE + 9 * 0x80;
const COUNTED: usize = 0x580;
const MODEL: usize = 0x688;
const SHOWING: usize = 0xbf040d;
const KNIFE: u8 = 0;
const OTHERS: [u8; 3] = [13, 25, 3];
pub(crate) const BAG: usize = 0xe84ec6;
unsafe fn bag() -> bool { rd::<u8>(modv(BAG)) != 0 }
static WORN: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);
const TAP: f32 = 0.25;
const BLADE: [f32; 3] = [-0.077, 0.10, 0.295];

struct S {
    hand: Option<usize>,
    number: Option<usize>,
    down: bool,
    turn: f32,
    trigger: bool,
    pressed: Option<Instant>,
    belt: Option<([V3; 2], Instant)>,
    was: Option<([V3; 4], V3, Instant)>,
    struck: Vec<(usize, Instant)>,
}
static ST: Mutex<S> = Mutex::new(S { hand: None, number: None, down: false, turn: -90.0, trigger: false, pressed: None, belt: None, was: None, struck: Vec::new() });
fn st() -> std::sync::MutexGuard<'static, S> { ST.lock().unwrap_or_else(|e| e.into_inner()) }

fn on() -> bool { cfg::get().knife > 0.0 }
unsafe fn item() -> Option<usize> {
    let e: usize = rd(modv(RECORD));
    object(e, 0xa90).then_some(e)
}
pub fn holds(i: usize) -> bool { on() && st().hand == Some(i) }

unsafe fn pose(i: usize, turn: f32) -> Option<P7> {
    let h = climb::hand(i)?;
    let (s, c) = (turn.to_radians() * 0.5).sin_cos();
    Some(gun::compose(P7 { p: h.0, q: h.1 }, P7 { p: [0.0; 3], q: [s, 0.0, 0.0, c] }))
}

thread_local! { static OTHER: Cell<bool> = const { Cell::new(false) }; }
thread_local! { static HELD: Cell<Option<P7>> = const { Cell::new(None) }; }

pub unsafe fn worn(at: usize, yes: usize) -> usize {
    if !on() { return yes; }
    match rd::<u8>(at + 9) {
        KNIFE => {
            let y = !bag() || yes as u8 != 0 || st().hand.is_some();
            WORN.store(y, std::sync::atomic::Ordering::Relaxed);
            yes & !0xff | y as usize
        }
        n if OTHERS.contains(&n) && !bag() => yes & !0xff,
        _ => yes,
    }
}
pub unsafe fn belt(at: usize, shown: usize) -> usize {
    if !on() { return shown; }
    match rd::<u8>(at + 9) {
        KNIFE => {
            let y = !bag() || shown as u8 != 0 || st().hand.is_some();
            WORN.store(y, std::sync::atomic::Ordering::Relaxed);
            shown & !0xff | y as usize
        }
        n if OTHERS.contains(&n) && !bag() => shown & !0xff,
        _ => shown,
    }
}
pub unsafe fn belt_instead(at: usize, item: usize) -> bool {
    if !on() || rd::<u8>(at + 9) != KNIFE || bag() { return false; }
    let s: usize = rd(modv(HANDS));
    if ok_ptr(s) {
        let h = build().hands;
        for i in 0..2 {
            let r = s + 0xcf8 + i * h.step;
            if rd::<u8>(r + h.held) != 0 && rd::<usize>(r + h.item) == item { return false; }
        }
    }
    static TOLD: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);
    if !TOLD.swap(true, std::sync::atomic::Ordering::Relaxed) { log("[knife] throwing knives carried: the belt shows the combat knife all the same"); }
    true
}
const TRENCH: &str = "dynamic\\objects\\knives\\knive_01";
const TRENCH_TURN: f32 = 90.0;
const TRENCH_MOVE: f32 = 0.13;
const TRENCH_BLADE: [f32; 3] = [-0.12, 0.12, 0.37];
static TRENCH_SHOWS: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);
fn trench_shows() -> bool { TRENCH_SHOWS.load(std::sync::atomic::Ordering::Relaxed) }
unsafe fn fitted(p: P7) -> P7 {
    if !trench_shows() { return p; }
    let (s, c) = (TRENCH_TURN.to_radians() * 0.5).sin_cos();
    gun::compose(p, P7 { p: [0.0, 0.0, TRENCH_MOVE], q: [0.0, 0.0, s, c] })
}
const COPY_SCALE: f32 = 1.2;
const COPY_MOVE_UP: f32 = 0.05;
unsafe fn fitted_held(p: P7, down: bool) -> P7 {
    let p = fitted(p);
    if build().copies.is_none() || !trench_shows() || down { return p; }
    gun::compose(p, P7 { p: [0.0, 0.0, COPY_MOVE_UP], q: [0.0, 0.0, 0.0, 1.0] })
}
const SHOWN: usize = 0x5e0;
struct Models {
    part: usize,
    own: usize,
    trench: usize,
    was_trench: bool,
    copy_entry: usize,
    copy_own: usize,
    copy_ref: bool,
}
const NO_MODELS: Models = Models { part: 0, own: 0, trench: 0, was_trench: false, copy_entry: 0, copy_own: 0, copy_ref: false };
static MODELS: Mutex<Models> = Mutex::new(NO_MODELS);
static AT: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);

unsafe fn refs<'a>(m: usize) -> &'a std::sync::atomic::AtomicI32 { &*((m + 0x14) as *const std::sync::atomic::AtomicI32) }
unsafe fn is_model(m: usize) -> bool { object(m, 0x140) && rd::<usize>(m) == exe(MODEL_KIND) }
unsafe fn let_go(m: usize) {
    if !is_model(m) { return; }
    if refs(m).fetch_sub(1, std::sync::atomic::Ordering::SeqCst) == 1 {
        let drop: unsafe extern "system" fn(*mut usize, usize) -> u32 = std::mem::transmute(exe(DROP_MODEL));
        let mut slot = m;
        drop(&mut slot, m);
    }
}
unsafe fn made(text: &str) -> usize {
    let name: unsafe extern "system" fn(usize, *const u8, u32, u32) -> u32 = std::mem::transmute(exe(NAME_OF));
    let load: unsafe extern "system" fn(usize, *mut usize, *const u32, *mut usize, u32, *mut usize) -> usize = std::mem::transmute(exe(LOAD_MODEL));
    let n = name(rd(exe(NAMES)), text.as_ptr(), text.len() as u32, 0);
    let (mut out, mut a, mut c) = (0usize, 0usize, 0usize);
    load(exe(RENDERER), &mut out, &n, &mut a, 3, &mut c);
    if is_model(out) { out } else { 0 }
}
pub unsafe fn ends(part: usize) {
    let mut m = MODELS.lock().unwrap_or_else(|e| e.into_inner());
    if part == 0 || m.part != part { return; }
    if rd::<usize>(part + SHOWN) == m.trench && m.own != 0 { wr(part + SHOWN, m.own); }
    if let Some(c) = build().copies {
        if m.copy_entry != 0 && alive(m.copy_entry, c.step) && rd::<usize>(m.copy_entry + c.model) == m.trench && m.copy_ref {
            wr(m.copy_entry + c.model, m.copy_own);
            let_go(m.trench);
        }
    }
    if m.trench != m.own { let_go(m.trench); }
    *m = NO_MODELS;
    TRENCH_SHOWS.store(false, std::sync::atomic::Ordering::Relaxed);
    log("[knife] its model is taken down with the level");
}
unsafe fn models() {
    let mut m = MODELS.lock().unwrap_or_else(|e| e.into_inner());
    let Some(it) = item() else { return };
    let part: usize = rd(it + MODEL);
    if !object(part, 0x5f0) { return; }
    let here: usize = rd(part + SHOWN);
    if !is_model(here) { return; }
    if part != m.part || here != m.own && here != m.trench {
        (m.part, m.own, m.trench, m.was_trench) = (part, here, 0, false);
        TRENCH_SHOWS.store(false, std::sync::atomic::Ordering::Relaxed);
    }
    if m.trench == 0 {
        let t = Instant::now();
        m.trench = made(TRENCH);
        log(&format!("[knife] the combat knife's model: {:x} ({:.1} ms)", m.trench, t.elapsed().as_secs_f32() * 1000.0));
        if m.trench == 0 { m.trench = m.own; }
    }
    let on_bag = bag() && st().hand.is_none();
    let want = if on_bag || thrown(it) { m.own } else { m.trench };
    let trench = want == m.trench;
    if let Some(c) = build().copies { belt_copy(&mut m, c, trench); }
    if rd::<usize>(part + SHOWN) != want {
        wr(part + SHOWN, want);
        m.was_trench = want != m.own;
        TRENCH_SHOWS.store(m.was_trench, std::sync::atomic::Ordering::Relaxed);
        log(if m.was_trench { "[knife] at the belt: the combat knife" } else { "[knife] at the belt: a throwing knife" });
    }
}
unsafe fn thrown(item: usize) -> bool {
    let at = AT.load(std::sync::atomic::Ordering::Relaxed);
    let Some(o) = build().throwable else { return false };
    alive(at + o, 1) && rd::<u8>(at + o) == KNIFE && rd::<u16>(item + 0xa80) > 0
}

pub unsafe fn draw(at: usize, item: usize, f: impl Fn(usize) -> usize) -> usize {
    if !on() || rd::<u8>(at + 9) != KNIFE { return f(item); }
    AT.store(at, std::sync::atomic::Ordering::Relaxed);
    let item = if item == 0 && WORN.load(std::sync::atomic::Ordering::Relaxed) { self::item().filter(|e| rd::<usize>(e + MODEL) != 0).unwrap_or(0) } else { item };
    if item == 0 { return f(0); }
    let (hand, turn) = { let s = st(); (s.hand, s.turn) };
    if let Some(i) = hand { HELD.set(pose(i, turn)); }
    OTHER.set(true);
    let r = f(item);
    OTHER.set(false);
    HELD.set(None);
    r
}
thread_local! { static COPY: Cell<bool> = const { Cell::new(false) }; }
pub unsafe fn held_state(at: usize) -> Option<[u8; 0x50]> {
    if !on() || rd::<u8>(at + 9) != KNIFE || build().copies.is_none() { return None; }
    let (hand, turn) = { let s = st(); (s.hand, s.turn) };
    let p = pose(hand?, turn)?;
    let mut s = [0u8; 0x50];
    std::ptr::copy_nonoverlapping(&p as *const P7 as *const u8, s.as_mut_ptr().add(0x24), 28);
    s[0x40] = 1;
    Some(s)
}
pub fn knife_item() -> Option<usize> { unsafe { item() } }
pub unsafe fn draw_copy(_at: usize, f: impl Fn() -> usize) -> usize {
    let (hand, turn) = { let s = st(); (s.hand, s.turn) };
    if let Some(i) = hand { HELD.set(pose(i, turn)); }
    OTHER.set(true);
    COPY.set(true);
    let r = f();
    COPY.set(false);
    OTHER.set(false);
    HELD.set(None);
    r
}
unsafe fn knife_copy(c: Copies) -> Option<usize> {
    let at = AT.load(std::sync::atomic::Ordering::Relaxed);
    if !alive(at.wrapping_sub(0x10) + c.belt, 2) || rd::<u8>(at - 0x10 + c.belt + 1) == 0 { return None; }
    let id = rd::<u8>(at - 0x10 + c.belt) as usize;
    let n: usize = rd(mod_here(c.count_at));
    let e = mod_here(c.list) + id * c.step;
    (id < n && alive(e, c.step)).then_some(e)
}
unsafe fn belt_copy(m: &mut Models, c: Copies, trench: bool) {
    let Some(e) = knife_copy(c) else { return };
    let here: usize = rd(e + c.model);
    if e != m.copy_entry || here != m.trench && here != m.copy_own {
        if !is_model(here) { return; }
        (m.copy_entry, m.copy_own, m.copy_ref) = (e, here, false);
    }
    let want = if trench && is_model(m.trench) && m.trench != m.copy_own { m.trench } else { m.copy_own };
    if here == want { return; }
    if want == m.trench && !m.copy_ref { refs(m.trench).fetch_add(1, std::sync::atomic::Ordering::SeqCst); m.copy_ref = true; }
    wr(e + c.model, want);
    if want != m.trench && here == m.trench && m.copy_ref { let_go(m.trench); m.copy_ref = false; }
}
pub unsafe fn copy_show(id: usize, place: usize, f: impl Fn(usize) -> usize) -> usize {
    let Some(c) = build().copies else { return f(place) };
    let at = AT.load(std::sync::atomic::Ordering::Relaxed);
    if !on() || !alive(at.wrapping_sub(0x10) + c.belt, 8) || bag() { return f(place); }
    let (base, id) = (at - 0x10, id as u8 as usize);
    let hidden = [0u8; 0x40];
    if rd::<u8>(base + c.belt + 1) != 0 && id == rd::<u8>(base + c.belt) as usize {
        if st().hand.is_some() { return f(hidden.as_ptr() as usize); }
        if rd::<u8>(place + 0x30) != 0 { return f(place); }
        let mut out = [0u8; 0x100];
        let where_: unsafe extern "system" fn(usize, usize) -> usize = std::mem::transmute(mod_here(c.place));
        return f(where_(at, out.as_mut_ptr() as usize));
    }
    if cfg::get().throwables_at_hip > 0.0 {
        for i in 1..4 {
            if rd::<u8>(base + c.belt + 2 * i + 1) != 0 && id == rd::<u8>(base + c.belt + 2 * i) as usize { return f(hidden.as_ptr() as usize); }
        }
    }
    f(place)
}
pub unsafe fn bone(out: usize) {
    if OTHER.get() && rd::<u8>(out + 2) == 0 { wr(out, 0u16); wr(out + 2, 1u8); }
}
pub unsafe fn order(o: usize, n: usize) {
    if !on() || item() != Some(rd(o + 0x10)) { return; }
    if let Some(p) = HELD.get() {
        let down = st().down;
        wr(o + 0x170, 0u8);
        wr(o + 0x1b4, 0u8);
        wr(o + 0x178, fitted_held(p, down));
        wr(o + 0x194, 1u8);
        if COPY.get() { wr(o + 0x1f4, rd::<f32>(o + 0x1f4) * COPY_SCALE); }
        st().number = Some(n as u8 as usize);
    } else if rd::<u8>(o + 0x1b4) != 0 {
        let body: usize = rd(o + 0x148);
        if !alive(body + 0x100, 0x40) { return; }
        let (e, p): ([[f32; 4]; 4], P7) = (rd(body + 0x100), rd(o + 0x198));
        let w = |a: V3| { let w = |j: usize| e[0][j] * a[0] + e[1][j] * a[1] + e[2][j] * a[2] + e[3][j]; [w(0), w(1), w(2)] };
        let z = if trench_shows() { TRENCH_BLADE } else { BLADE };
        let ends = [w(add(p.p, rot(p.q, [0.0, 0.0, z[0]]))), w(add(p.p, rot(p.q, [0.0, 0.0, z[2]])))];
        if ends.iter().all(|a| fin(*a)) && !bag() { st().belt = Some((ends, Instant::now())); }
        wr(o + 0x198, fitted(rd::<P7>(o + 0x198)));
    }
}
pub(crate) const KEPT: usize = 0xc6ce70;
pub unsafe fn after_matrices(k: &Skel, mats: usize) {
    if !on() { return; }
    let (i, turn, n, down) = { let s = st(); let Some(i) = s.hand else { return }; (i, s.turn, s.number, s.down) };
    let (Some(p), Some(n)) = (pose(i, turn).map(|p| fitted_held(p, down)), n) else { return };
    let at = modv(KEPT) + n * 0x458;
    let old: P7 = rd(at + 0xa8 + 0x178);
    if cfg::get().log_knife > 1.0 {
        let b: [f32; 12] = rd(mats + [21, 46][i] * 0x90);
        let e = k.entity_matrix();
        let w = |j: usize| e[0][j] * b[3] + e[1][j] * b[7] + e[2][j] * b[11] + e[3][j];
        let bone = [w(0), w(1), w(2)];
        log(&format!("[lag] order {:.4} now {:.4} from the bone", len(sub(old.p, bone)), len(sub(p.p, bone))));
    }
    if rd::<u8>(at + 0xa8 + 0x194) == 0 || len(sub(old.p, p.p)) > 1.5 { return; }
    let take: unsafe extern "system" fn(usize) -> u32 = std::mem::transmute(modv(LOCK));
    let give: unsafe extern "system" fn(usize) = std::mem::transmute(modv(UNLOCK));
    if take(at + 0x50) != 0 { return; }
    wr(at + 0xa8 + 0x178, p);
    give(at + 0x50);
}

pub(crate) const PUNCHING: usize = 0x2aa60a;
pub unsafe fn fists(out: usize) {
    if !on() { return; }
    let Some(i) = st().hand else { return };
    if came_from(modv(PUNCHING)) { wr(out + i * 0x48, 0u8); }
}
unsafe fn came_from(at: usize) -> bool {
    #[link(name = "kernel32")]
    extern "system" { fn RtlCaptureStackBackTrace(skip: u32, n: u32, out: *mut usize, hash: *mut u32) -> u16; }
    let mut s = [0usize; 4];
    RtlCaptureStackBackTrace(1, 4, s.as_mut_ptr(), std::ptr::null_mut());
    s.contains(&at)
}
pub unsafe fn carried(it: usize, n: usize) -> usize {
    if n as u16 != 0 || !on() || it != rd::<usize>(modv(RECORD)) + COUNTED { return n; }
    if came_from(exe(SHOWING)) { 1 } else { n }
}

pub unsafe fn takes(i: usize) -> bool {
    if !on() || i > 1 { return false; }
    let mut s = st();
    if s.hand.is_some() { return s.hand == Some(i); }
    if bag() { return false; }
    let Some(([a, b], t)) = s.belt else { return false };
    let Some((p, _, raw, _)) = climb::hand(i) else { return false };
    let u = crate::body::units();
    let (d, along) = [p, raw].map(|h| inside(h, a, b)).into_iter().min_by(|x, y| x.0.total_cmp(&y.0)).unwrap();
    let d = d / u;
    if cfg::get().log_knife > 0.0 { log(&format!("[knife] a grip {d:.2} m from its blade, at {:.0}% of its length", along * 100.0)); }
    if t.elapsed().as_secs_f32() > 0.5 || d > cfg::get().knife_reach || !(0.0..=1.0).contains(&along) || item().is_none() { return false; }
    let Some(up) = pose(i, -90.0).map(|h| rot(h.q, [0.0, 0.0, 1.0])) else { return false };
    let k = dot(up, mul(sub(b, a), 1.0 / len(sub(b, a)).max(1e-6)));
    let face = input::with(|x| x.grip[i].map(|g| unrot([g.orientation.x, g.orientation.y, g.orientation.z, g.orientation.w], [0.0, 1.0, 0.0])[1]));
    s.hand = Some(i);
    s.down = if k.abs() > 0.3 { k < 0.0 } else { face.unwrap_or(1.0) >= 0.0 };
    s.turn = if s.down { 90.0 } else { -90.0 };
    s.was = None;
    s.trigger = true;
    s.pressed = None;
    log(&format!("[knife] in the {} hand, point {}, {d:.2} m from its blade (fist along it {k:.2}, face up {:.2})", ["left", "right"][i], if s.down { "down" } else { "up" }, face.unwrap_or(0.0)));
    drop(s);
    input::pulse(i, 0.4, 40);
    sound("knife_draw.wav", cfg::get().knife_draw_sound);
    true
}
fn inside(h: V3, a: V3, b: V3) -> (f32, f32) {
    let d = sub(b, a);
    let t = dot(sub(h, a), d) / dot(d, d).max(1e-9);
    (len(sub(h, add(a, mul(d, t)))), t)
}
pub fn sound(name: &'static str, k: f32) {
    let loud = cfg::get().knife_sound * k;
    if loud > 0.0 { crate::wav::play(name, loud); }
}

pub unsafe fn before_update(player: usize) {
    if !on() { let mut s = st(); s.hand = None; s.belt = None; return; }
    let Some(k) = Skel::get() else { return };
    if k.entity != player { return; }
    models();
    if cfg::get().log_knife > 1.0 { around(player); }
    let (held, armed) = { let s = st(); (s.hand.filter(|_| s.turn == if s.down { 90.0 } else { -90.0 }).map(|i| (i, s.down)), s.trigger) };
    dash::watch(player, held, armed);
    if let Some(who) = damage::blade_waits() { again(player, who); }
    let (sq, tr) = input::with(|i| (i.squeeze, i.trigger));
    let Some(i) = st().hand else { return };
    let mut s = st();
    if sq[i] < 0.3 || item().is_none() {
        s.hand = None;
        s.was = None;
        log("[knife] back at the belt");
        return;
    }
    let t = if s.trigger { tr[i] > 0.35 } else { tr[i] > 0.6 };
    if t && !s.trigger { s.pressed = Some(Instant::now()); }
    if !t && s.trigger {
        let short = s.pressed.is_some_and(|p| p.elapsed().as_secs_f32() < TAP && !dash::since(p));
        if short {
            s.down = !s.down;
            log(&format!("[knife] turned over: point {}", if s.down { "down" } else { "up" }));
            sound("knife_flip.wav", 1.0);
        }
        s.pressed = None;
    }
    s.trigger = t;
    let now = Instant::now();
    let dt = s.was.map_or(0.0125, |w| (now - w.2).as_secs_f32()).clamp(0.001, 0.1);
    let to = if s.down { 90.0 } else { -90.0 };
    let step = 180.0 / cfg::get().knife_turn.max(0.02) * dt;
    s.turn += (to - s.turn).clamp(-step, step);
    let Some(p) = pose(i, s.turn) else { s.was = None; return };
    if s.turn != to { s.was = None; return; }
    let on_it = |z: f32| add(p.p, rot(p.q, [0.0, 0.0, z]));
    let z = if trench_shows() { TRENCH_BLADE } else { BLADE };
    let pts = [on_it(z[1]), on_it((z[1] + z[2]) * 0.5), on_it(z[2]), p.p];
    let feet: V3 = rd(player + 0x130);
    let was = s.was.replace((pts, feet, now));
    let Some((old, from, t)) = was else { return };
    if !pts.iter().all(|a| fin(*a)) || t.elapsed().as_secs_f32() > 0.1 || len(sub(feet, from)) > 1.0 { return; }
    s.struck.retain(|x| x.1.elapsed().as_secs_f32() < 1.0);
    let struck = s.struck.clone();
    drop(s);
    if let Some((who, b)) = strike(player, &old, &pts, sub(feet, from), dt, rot(p.q, [0.0, 0.0, 1.0]), climb::hand(i).map_or(p.p, |h| h.2), &struck) {
        st().struck.push((who, now));
        if grabs::is_one(who) { damage::blade(who, b.power); }
        if b.cut { *HIT.lock().unwrap_or_else(|e| e.into_inner()) = Some(now); sound("knife_hit.wav", 1.0); }
        blow(player, &b);
        input::pulse(i, b.feel, 60);
    }
}

struct Blow {
    from: V3,
    along: V3,
    far: f32,
    power: f32,
    push: f32,
    feel: f32,
    cut: bool,
}
fn apart(p: V3, a: V3, b: V3) -> f32 {
    let d = sub(b, a);
    let t = (dot(sub(p, a), d) / dot(d, d).max(1e-9)).clamp(0.0, 1.0);
    len(sub(p, add(a, mul(d, t))))
}
unsafe fn strike(player: usize, old: &[V3; 4], now: &[V3; 4], walked: V3, dt: f32, blade: V3, raw: V3, struck: &[(usize, Instant)]) -> Option<(usize, Blow)> {
    let c = cfg::get();
    let u = crate::body::units();
    let scene = climb::Scene::lock()?;
    let near: Vec<(usize, Vec<V3>)> = grabs::near(now[3], 3.5 * u).into_iter().filter(|e| *e != player).map(|e| (e, grabs::bones(e))).collect();
    let m = dash::motion();
    let punch = m.fist > 0.8 && m.point < m.hand * 1.6;
    let meant = dash::meant();
    if !punch && meant != dash::Move::None {
        let from = sub(camera().pos, [0.0, 0.25 * u, 0.0]);
        let tip = add(raw, mul(blade, 0.37 * u));
        let met = near.iter().filter(|(e, _)| grabs::health(*e) > 0.0 && !struck.iter().any(|x| x.0 == *e && x.1.elapsed().as_secs_f32() < c.knife_again.max(0.35)))
            .flat_map(|(e, b)| b.iter().map(move |p| (apart(*p, from, tip), *e, *p))).min_by(|a, b| a.0.total_cmp(&b.0)).filter(|x| x.0 < 0.40 * u);
        if let Some((d, e, at)) = met {
            let (kind, power, feel) = if meant == dash::Move::Thrust { ("thrust", c.knife_stab, 0.9) } else { ("cut", c.knife_cut, 0.6) };
            let way = sub(at, from);
            let along = mul(way, 1.0 / len(way).max(1e-3));
            log(&format!("[knife] {kind} (hand {:.1} m/s, point {:.1}) into {e:x}, {:.2} m beside its bone, {:.2} m from him", m.hand, m.point, d / u, len(way) / u));
            let back = (0.7 * u).min(len(way));
            return Some((e, Blow { from: sub(at, mul(along, back)), along, far: back + 0.25 * u, power, push: 1.0, feel, cut: meant != dash::Move::Thrust }));
        }
    }
    for n in if punch { [3, 2, 1, 0] } else { [2, 1, 0, 3] } {
        if n == 3 && !punch { continue; }
        let d = sub(now[n], old[n]);
        let v = mul(sub(d, walked), 1.0 / dt / u);
        let (speed, way) = (len(v), len(d));
        let least = if n == 3 { c.knife_punch_speed } else { c.knife_speed };
        if speed < least || speed > 25.0 || way < 1e-4 || n == 3 && (dot(v, blade) / speed).abs() > 0.7 { continue; }
        let dir = mul(d, 1.0 / way);
        let r = if n == 3 { 0.05 } else { 0.015 } * u;
        let mut best: Option<(f32, usize, V3)> = None;
        for (e, b) in &near {
            for p in b {
                let mut d = apart(*p, old[n], now[n]);
                if n != 3 { d = d.min(apart(*p, now[0], now[2])); }
                if best.is_none_or(|x| d < x.0) { best = Some((d, *e, *p)); }
            }
        }
        if c.log_knife > 1.0 { log(&format!("[swing] point {n} {speed:.1} m/s at {:.2?}: {} near, the nearest bone {:.2} m", now[n], near.len(), best.map_or(99.0, |x| x.0 / u))); }
        let flesh = if dash::meant() != dash::Move::None { c.knife_flesh.max(0.30) } else { c.knife_flesh } * u;
        let (hit, at, body) = match best.filter(|x| x.0 < flesh) {
            Some((_, e, p)) => (e, p, true),
            None => match scene.meets(old[n], dir, r, way) {
                Some((h, _)) => match near.iter().flat_map(|(e, b)| b.iter().map(move |p| (len(sub(*p, h.p)), *e, *p))).min_by(|a, b| a.0.total_cmp(&b.0)).filter(|x| x.0 < 0.35 * u) {
                    Some((_, e, p)) => (e, p, true),
                    None => (h.actor, h.p, false),
                },
                None => continue,
            },
        };
        let last = struck.iter().rev().find(|x| x.0 == hit).map(|x| x.1.elapsed().as_secs_f32());
        if last.is_some_and(|t| t < if body { c.knife_again } else { 0.5 }) { return None; }
        let into = dot(v, blade) / speed;
        let (kind, power, push, feel) = match n {
            3 => ("the knuckles", c.knife_fist, c.knife_fling, 1.0),
            _ if dash::meant() == dash::Move::Thrust || into > 0.7 && speed >= c.knife_thrust_at => ("thrust", c.knife_stab, 1.0, 0.9),
            _ => ("slash", c.knife_cut, 1.0, 0.6),
        };
        log(&format!("[knife] {kind} at {speed:.1} m/s into {} {hit:x}, point {n}, along the blade {into:.2}", if body { "somebody" } else { "a thing" }));
        let along = if kind == "thrust" { blade } else { dir };
        let back = if body { 0.7 } else { 0.22 } * u;
        return Some((hit, Blow { from: sub(at, mul(along, back)), along, far: back + 0.25 * u, power, push, feel, cut: body && kind == "slash" }));
    }
    None
}

unsafe fn again(player: usize, who: usize) {
    let u = crate::body::units();
    let b: Vec<V3> = grabs::bones(who);
    if b.is_empty() { return; }
    let mid = mul(b.iter().fold([0.0; 3], |a, p| add(a, *p)), 1.0 / b.len() as f32);
    let from = sub(camera().pos, [0.0, 0.2 * u, 0.0]);
    let way = sub(mid, from);
    let l = len(way);
    if l < 0.05 || l > 3.0 * u { return; }
    if cfg::get().log_knife > 0.0 { log(&format!("[knife] the blow met nothing: again, at its middle, {:.2} m away", l / u)); }
    blow(player, &Blow { from, along: mul(way, 1.0 / l), far: l + 0.6 * u, power: 0.0, push: 1.0, feel: 0.0, cut: false });
}

thread_local! { static BLOW: Cell<Option<(V3, V3, f32, f32)>> = const { Cell::new(None) }; }
unsafe fn blow(player: usize, b: &Blow) {
    let f: unsafe extern "system" fn(usize) = std::mem::transmute(exe(PUNCH));
    BLOW.set(Some((b.from, b.along, b.far, b.push)));
    f(player);
    BLOW.set(None);
}
pub unsafe fn shape(from: usize, along: usize, weights: usize) {
    let Some((p, d, far, push)) = BLOW.get() else { return };
    wr(from, p);
    wr(along, d);
    let w: [f32; 3] = rd(weights);
    if cfg::get().log_knife > 0.0 { log(&format!("[knife] the game's weights {w:?} how far {} {}", rd::<f32>(weights + 0x28), rd::<f32>(weights + 0x38))); }
    wr(weights + 8, w[2] * push);
    wr(weights + 0x28, far);
    wr(weights + 0x38, far + 0.1);
}

pub unsafe fn on_line(player: usize, from: V3, to: V3) -> Vec<usize> {
    let f: unsafe extern "system" fn(*mut usize, usize, *const V3, *const V3) -> usize = std::mem::transmute(modv(ON_LINE));
    let mut out = [0usize; 12];
    f(out.as_mut_ptr(), player, &from, &to);
    out[..out[8].min(8)].iter().copied().filter(|e| *e != player && object(*e, 0x900)).collect()
}

unsafe fn around(player: usize) {
    static LAST: Mutex<Option<Instant>> = Mutex::new(None);
    let mut l = LAST.lock().unwrap_or_else(|e| e.into_inner());
    if l.is_some_and(|t| t.elapsed().as_secs_f32() < 1.0) { return; }
    *l = Some(Instant::now());
    let u = crate::body::units();
    let feet: V3 = rd(player + 0x130);
    let mut seen: Vec<usize> = vec![];
    for h in [0.4, 0.9, 1.5] {
        for a in 0..240 {
            let (s, c) = (a as f32 * 1.5f32).to_radians().sin_cos();
            let from = add(feet, [0.0, h * u, 0.0]);
            for e in on_line(player, from, add(from, [s * 80.0, 0.0, c * 80.0])) { if !seen.contains(&e) { seen.push(e); } }
        }
    }
    let t: Vec<String> = seen.iter().map(|e| { let p: V3 = rd(e + 0x130); format!("{e:x} table {:x} at {p:.1?} {:.1} m flags {:x}", rd::<usize>(*e) - exe(0), len(sub(p, feet)) / u, rd::<u32>(e + 0x44)) }).collect();
    log(&format!("[around] feet {feet:.2?}: {} {}", t.len(), t.join(" | ")));
}

const SWINGS: [&str; 4] = ["monsters\\arahnid\\arahnid_swing1", "monsters\\arahnid\\arahnid_swing2", "monsters\\arahnid\\arahnid_swing3", "monsters\\arahnid\\arahnid_swing4"];
static HIT: Mutex<Option<Instant>> = Mutex::new(None);
pub unsafe fn heard(player: usize, hand: usize, thrust: bool) {
    let loud = cfg::get().knife_sound;
    if loud <= 0.0 { return; }
    if HIT.lock().unwrap_or_else(|e| e.into_inner()).is_some_and(|t| t.elapsed().as_secs_f32() < 0.45) { return; }
    if crate::wav::play(if thrust { "knife_thrust.wav" } else { "knife_swing.wav" }, loud) { return; }
    static TURN: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);
    let text = SWINGS[TURN.fetch_add(1, std::sync::atomic::Ordering::Relaxed) % SWINGS.len()];
    let name: unsafe extern "system" fn(usize, *const u8, u32, u32) -> u32 = std::mem::transmute(exe(NAME_OF));
    let play: unsafe extern "system" fn(usize, *const u32, u32, *const u8) = std::mem::transmute(exe(PLAY_AT));
    let n = name(rd(exe(NAMES)), text.as_ptr(), text.len() as u32, 0);
    let _ = hand;
    play(player, &n, 0, c"knife".as_ptr() as *const u8);
}
