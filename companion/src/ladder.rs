use crate::{cfg, game::*, input, log, m::*};
use std::sync::Mutex;

const ON: usize = 0x1120;
const LOW: usize = 0x160;
const HIGH: usize = 0x170;

struct S {
    all: Vec<usize>,
    next: usize,
    found: Vec<usize>,
    list: usize,
    at: [bool; 2],
    sign: bool,
    slots: Slots,
    level: usize,
}
static ST: Mutex<S> = Mutex::new(S { all: Vec::new(), next: 0, found: Vec::new(), list: 0, at: [false; 2], sign: false, slots: Slots::new(16), level: 0 });
fn st() -> std::sync::MutexGuard<'static, S> { ST.lock().unwrap_or_else(|e| e.into_inner()) }

pub fn on() -> bool { let c = cfg::get(); c.ladders > 0.0 && c.climb > 0.0 }
unsafe fn is_one(e: usize) -> bool { alive(e, 0x180) && rd::<usize>(e) == exe(LADDER_KIND) }

pub unsafe fn before_update() {
    if !on() { return; }
    let level: usize = rd(exe(ENTITIES));
    if !alive(level, 0x18) { return; }
    let list: usize = rd(level + 0x10);
    let mut s = st();
    if list != s.list || level != s.level { (s.list, s.level, s.next) = (list, level, 0); s.all.clear(); s.found.clear(); s.slots.clear(); }
    const PIECE: usize = 1700;
    if !alive(list + s.next * 8, PIECE.min(65535 - s.next) * 8) { return; }
    for i in s.next..(s.next + PIECE).min(65535) {
        let e: usize = rd(list + i * 8);
        if s.slots.check(i, e, |e| is_one(e)) { s.found.push(e); }
    }
    s.next += PIECE;
    if s.next >= 65535 {
        s.next = 0;
        s.slots.swept();
        let f = std::mem::take(&mut s.found);
        if f.len() != s.all.len() { log(&format!("[ladder] {} in this level", f.len())); }
        s.all = f;
    }
}
pub unsafe fn rides(player: usize) -> bool {
    let l: usize = rd(player + ON);
    if !alive(l, 8) { return false; }
    let e: usize = rd(l);
    e > 0xe0 && is_one(e - 0xe0)
}

#[derive(Clone, Copy)]
pub struct At {
    pub p: V3,
    pub n: V3,
    pub rungs: bool,
}
pub unsafe fn at(palm: V3, eye: V3) -> Option<At> {
    if !on() { return None; }
    let u = crate::body::units();
    let all = st().all.clone();
    for e in all {
        if !is_one(e) { continue; }
        let m: [[f32; 4]; 4] = rd(e + 0x100);
        if len(sub(palm, [m[3][0], palm[1], m[3][2]])) > 4.0 * u { continue; }
        let (lo, hi): (V3, V3) = (rd(e + LOW), rd(e + HIGH));
        let p = to_model(&m, palm);
        let (side, over) = (0.16 * u, 0.70 * u);
        if p[0] < lo[0] - side || p[0] > hi[0] + side || p[1] < lo[1] - side || p[1] > hi[1] + over { continue; }
        let z = lo[2].clamp(-0.35 * u, 0.35 * u) + 0.03 * u;
        if (p[2] - z).abs() > 0.30 * u { continue; }
        let front = if to_model(&m, eye)[2] >= z { 1.0 } else { -1.0 };
        let q = [p[0].clamp(lo[0], hi[0]), p[1].min(hi[1]), z];
        let w: V3 = std::array::from_fn(|j| m[0][j] * q[0] + m[1][j] * q[1] + m[2][j] * q[2] + m[3][j]);
        return Some(At { p: w, n: mul([m[2][0], m[2][1], m[2][2]], front), rungs: p[1] <= hi[1] + 0.05 * u });
    }
    None
}

fn x_down() -> bool { input::with(|i| i.buttons.iter().any(|(k, v)| *v && (k.ends_with("/left/input/x/click") || k.ends_with("/left/input/a/click")))) }
pub unsafe fn decides(hands: usize, go: impl FnOnce() -> usize) -> usize {
    if !on() { st().sign = false; return go(); }
    let mut at = [false; 2];
    for (i, a) in at.iter_mut().enumerate() {
        let r = hands + i * 0x18;
        let e: usize = rd(r + 8);
        *a = e != 0 && is_one(e);
        if *a { wr(r + 2, x_down() as u8); wr(r + 3, 0u8); }
    }
    st().at = at;
    let out = go();
    let (hand, known): (u8, u8) = (rd(out), rd(out + 1));
    st().sign = known != 0 && at[(hand & 1) as usize];
    out
}
pub fn sign(hand: u16) -> u16 { if on() && st().sign { hand & 0xff } else { hand } }
