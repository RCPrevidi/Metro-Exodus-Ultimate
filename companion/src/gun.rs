//! 3 - the gun stays where it is when the main hand lets go of a two-handed hold. The mod places a gun from the hands
//! that hold it (`PLACE`, a pose: position and quaternion, world); with the support hand alone it turns the gun onto
//! that controller. Here the gun keeps its place in the support hand instead, as if the stock sat on the shoulder, so the
//! main hand is free for the bolt. Changed inside the mod's own placing, so its bolt, magazine and hand points follow.
use crate::{cfg, game::*, log, m::*};
use std::sync::Mutex;
use std::time::Instant;

#[derive(Clone, Copy, Debug)]
#[repr(C)]
pub struct P7 {
    pub p: V3,
    pub q: Q,
}
const ID: P7 = P7 { q: [0.0, 0.0, 0.0, 1.0], p: [0.0; 3] };
type Compose = unsafe extern "system" fn(*mut P7, *const P7, *const P7) -> *mut P7;
type Inverse = unsafe extern "system" fn(*mut P7, *const P7) -> *mut P7;
/// the mod's own pose maths, so the conventions cannot differ
pub unsafe fn compose(a: P7, b: P7) -> P7 {
    let f: Compose = std::mem::transmute(modv(0x2a04b0));
    let mut o = ID;
    f(&mut o, &a, &b);
    o
}
unsafe fn inverse(a: P7) -> P7 {
    let f: Inverse = std::mem::transmute(modv(0x2a0f60));
    let mut o = ID;
    f(&mut o, &a);
    o
}
fn good(p: &P7) -> bool {
    let n: f32 = p.q.iter().map(|x| x * x).sum();
    fin(p.p) && (n - 1.0).abs() < 0.05
}
fn blend(a: P7, b: P7, t: f32) -> P7 {
    let d: f32 = (0..4).map(|i| a.q[i] * b.q[i]).sum();
    let s = if d < 0.0 { -1.0 } else { 1.0 };
    let mut q = [0.0; 4];
    for i in 0..4 { q[i] = a.q[i] * (1.0 - t) + b.q[i] * s * t; }
    let n = q.iter().map(|x| x * x).sum::<f32>().sqrt().max(1e-6);
    P7 { q: q.map(|x| x / n), p: add(mul(a.p, 1.0 - t), mul(b.p, t)) }
}

struct S {
    item: usize,
    mask: u8,
    main: u8,
    /// the gun in each hand's frame while both held it
    rel: [P7; 2],
    stock: bool,
    back: Option<(Instant, P7)>,
    last: P7,
    seen: Option<Instant>,
    trace: u32,
}
static ST: Mutex<S> = Mutex::new(S { item: 0, mask: 0, main: 1, rel: [ID; 2], stock: false, back: None, last: ID, seen: None, trace: 0 });

/// which hands hold this item (bit 0 left, bit 1 right), as the mod counts them
unsafe fn mask(h: usize, item: usize) -> u8 {
    let mut m = 0;
    for i in 0..2usize {
        let r = h + i * 0xb0;
        if item != 0 && rd::<u8>(r + 0x528) != 0 && rd::<u8>(r + 0x480) != 0 && rd::<usize>(r + 0x498) == item && rd::<u8>(h + 0x6d9 + i) == 0 {
            m |= 1 << i;
        }
    }
    m
}

/// After the mod has placed `item` from the hands: `out` is its pose (28 bytes) and a valid byte.
pub unsafe fn after_place(h: usize, out: usize, item: usize) {
    if rd::<u8>(out + 0x1c) == 0 { return; }
    let m = mask(h, item);
    if m == 0 { return; }
    let mut s = ST.lock().unwrap_or_else(|e| e.into_inner());
    // both hands were off it for a while: a new hold, not the old one going on
    if s.seen.is_some_and(|t| t.elapsed().as_secs_f32() > 0.5) { s.mask = 0; s.stock = false; s.back = None; }
    if s.item != item {
        // another thing in the other hand must not end a hold
        if s.seen.is_some_and(|t| t.elapsed().as_secs_f32() < 0.1) && s.mask != 0 { return; }
        s.item = item;
        s.mask = 0;
        s.stock = false;
        s.back = None;
    }
    let w: P7 = rd(out);
    if !good(&w) { return; }
    let main = (rd::<u8>(h + 0xd) & 1) as usize;
    let sup = 1 - main;
    // the mod's pose of each hand in the world, the same whether one or both hold
    let hand = |i: usize| rd::<P7>(h + 0x4a0 + i * 0xb0);
    let was = s.mask;
    s.mask = m;
    s.main = main as u8;
    s.seen = Some(Instant::now());
    let mut res = w;
    if m == 3 {
        if s.stock {
            s.stock = false;
            s.back = Some((Instant::now(), s.last));
            log("[gun] the main hand is back on the grip");
        }
        if let Some((t, from)) = s.back {
            let k = t.elapsed().as_secs_f32() / cfg::get().stock_return_seconds.max(0.001);
            if k >= 1.0 { s.back = None } else { res = blend(from, w, k * k * (3.0 - 2.0 * k)); }
        }
        // the hold to keep is the settled one, not the way back to it
        for i in 0..2 {
            let p = hand(i);
            if good(&p) { s.rel[i] = compose(inverse(p), res); }
        }
    } else if m == 1 << sup {
        if was == 3 && cfg::get().gunstock > 0.0 {
            s.stock = true;
            s.back = None;
            log(&format!("[gun] the main hand let go: the gun stays put (the mod would move it {:.1} cm)", len(sub(w.p, s.last.p)) * 100.0));
        }
        if s.stock {
            let p = hand(sup);
            if good(&p) { res = compose(p, s.rel[sup]); }
        }
    } else {
        s.stock = false;
        s.back = None;
    }
    if cfg::get().log_gun > 0.0 && (was != m || (s.trace > 0 && !s.stock)) {
        if was != m {
            s.trace = 12;
            let ax = |v: V3| compose(P7 { p: [0.0; 3], q: res.q }, P7 { p: v, q: ID.q }).p;
            log(&format!("[gun] axes x {:.2?} y {:.2?} z {:.2?} view {:.2?}", ax([1.0, 0.0, 0.0]), ax([0.0, 1.0, 0.0]), ax([0.0, 0.0, 1.0]), camera().fwd));
        }
        s.trace -= 1;
        log(&format!("[gun] mask {was}->{m} mod {:.3?} {:.3?} ours {:.3?} {:.3?} L {:.3?} {:.3?} R {:.3?}", w.p, w.q, res.p, res.q, hand(0).p, hand(0).q, hand(1).p));
    }
    s.last = res;
    if good(&res) && (s.stock || s.back.is_some()) {
        wr(out, res);
        // the mod's own record of where the gun is: the main hand finds the grip by it
        for r in [h + 0x618, h + 0x678] {
            if rd::<usize>(r) == item && rd::<u8>(r + 0x29) != 0 { wr(r + 0x2c, res); }
        }
    }
}

/// Is this place (world) at the gun in his hands: along it, and no more than a hand's width or two beside it?
pub unsafe fn beside(p: V3) -> bool {
    let s = ST.lock().unwrap_or_else(|e| e.into_inner());
    if s.mask == 0 || !s.seen.is_some_and(|t| t.elapsed().as_secs_f32() < 0.25) { return false; }
    let u = crate::body::units();
    let barrel = compose(P7 { p: [0.0; 3], q: s.last.q }, P7 { p: [0.0, 0.0, 1.0], q: ID.q }).p;
    let d = sub(p, s.last.p);
    let along = dot(d, barrel);
    (-0.35 * u..0.95 * u).contains(&along) && len(sub(d, mul(barrel, along))) < 0.20 * u
}

/// He aims: a gun in his hands with its barrel near where he looks.
pub unsafe fn aiming() -> bool {
    let s = ST.lock().unwrap_or_else(|e| e.into_inner());
    if s.mask == 0 || !s.seen.is_some_and(|t| t.elapsed().as_secs_f32() < 0.25) { return false; }
    let barrel = compose(P7 { p: [0.0; 3], q: s.last.q }, P7 { p: [0.0, 0.0, 1.0], q: ID.q }).p;
    dot(barrel, camera().fwd).clamp(-1.0, 1.0).acos().to_degrees() < cfg::get().aim_cone
}
