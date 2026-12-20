//! 12: the guns that open (the revolvers and the Ashot). The right stick's click opens one and its casings fall out; a light
//! flick shuts it. As in John Unchained, a fork of RDRVR (its actions.cpp).
//!
//! The mod keeps doing the work (motion, sounds, what is loaded and what is lost). It reads two things a frame, whether the
//! gun was flicked and how far the barrel looks up, and only these answers are changed here. Its drum or barrels go through
//! the states 0 shut, 1 opening, 3 open with something in it, 4 open and empty, and more on the way back.
use crate::{cfg, game::*, input, log, m::*};
use std::sync::Mutex;
use std::time::Instant;

struct S {
    /// the last time the mod asked about such a gun in his hand
    seen: Option<Instant>,
    click: Option<Instant>,
    /// what is in it is to fall out
    empty: bool,
    state: u8,
    open: Option<Instant>,
    /// frames in a row that were a flick
    hits: u32,
}
static ST: Mutex<S> = Mutex::new(S { seen: None, click: None, empty: false, state: 0, open: None, hits: 0 });
const OPENS: [&[u8]; 2] = [b"Revolver", b"Ashot"];
const FLICK_OPEN: u8 = 1;
const FLICK_SHUT: u8 = 2;

fn now(t: Option<Instant>, s: f32) -> bool { t.is_some_and(|t| t.elapsed().as_secs_f32() < s) }

/// The right stick was pressed. True: it is taken here, the mod must not see it (its knife).
pub fn clicked(down: bool, was: bool) -> bool {
    if cfg::get().click_opens <= 0.0 { return false; }
    let mut s = ST.lock().unwrap_or_else(|e| e.into_inner());
    if !now(s.seen, 0.2) { return false; }
    if down && !was && s.state == 0 { s.click = Some(Instant::now()); }
    true
}

/// does this gun open? (its definition begins with its name: text, length)
unsafe fn opens(def: usize) -> bool {
    if !alive(def, 0x10) { return false; }
    let (t, n): (usize, usize) = (rd(def), rd(def + 8));
    (5..64).contains(&n) && alive_text(t, n) && OPENS.iter().any(|o| o.len() <= n && o.iter().enumerate().all(|(i, c)| rd::<u8>(t + i) == *c))
}

/// Was the gun flicked? (the gun in hand, that hand's record, the mod's answer: 0 no, 1 open, 2 shut)
pub unsafe fn flicked(gun: usize, hand: usize, answer: u8) -> u8 {
    let c = cfg::get();
    if c.click_opens <= 0.0 || !opens(rd(gun + 0x38)) { return answer; }
    let mut s = ST.lock().unwrap_or_else(|e| e.into_inner());
    if !now(s.seen, 0.5) { (s.click, s.empty, s.open, s.hits) = (None, false, None, 0); }
    s.seen = Some(Instant::now());
    if s.state == 0 && now(s.click, 0.4) { return FLICK_OPEN; }
    s.click = None;
    // the flick to open is gone, so a careless turn never opens it
    if answer == FLICK_SHUT { return answer; }
    // shut: rolled, turned aside or thrown up, faster than this for two frames; not with the other hand at the rounds
    let other = if rd::<u8>(gun + 0x30) == 0 { 1 } else { 0 };
    let free = input::with(|i| i.trigger[other]) < 0.35;
    if !free || !s.open.is_some_and(|t| t.elapsed().as_secs_f32() > 0.3) { s.hits = 0; return 0; }
    let known = [0x1d, 0xd4, 0xe0, 0xf4].iter().all(|o| rd::<u8>(hand + o) != 0);
    let (q, w): (Q, V3) = (rd(hand + 0xc4), rd(hand + 0xe8));
    if !known || !fin(w) { s.hits = 0; return 0; }
    // the turn along the hand's own axes (x right, y up, z back); these poses are the runtime's, so the usual formula
    let turn = |axis: V3| dot(w, unrot(q, axis)).to_degrees();
    let (up, aside, roll) = (turn([1.0, 0.0, 0.0]), turn([0.0, 1.0, 0.0]), turn([0.0, 0.0, 1.0]));
    let most = up.max(aside.abs()).max(roll.abs());
    s.hits = if most >= c.close_flick { s.hits + 1 } else { 0 };
    if s.hits < 2 { return 0; }
    log(&format!("[opens] shut by a flick: roll {roll:.0}, aside {aside:.0}, up {up:.0} degrees a second"));
    (s.hits, s.open) = (0, None);
    FLICK_SHUT
}

/// Around the mod's step of the drum or barrels (it, what it is told): while the casings are to fall the barrel looks up.
pub unsafe fn step(it: usize, told: usize, go: impl FnOnce() -> usize) -> usize {
    let ours = cfg::get().click_opens > 0.0 && now(ST.lock().unwrap_or_else(|e| e.into_inner()).seen, 0.1);
    if !ours { return go(); }
    let before: u8 = rd(it + 0x5c);
    let tip = before == 3 && ST.lock().unwrap_or_else(|e| e.into_inner()).empty;
    let was: [u8; 5] = rd(told + 0xa8);
    if tip { wr(told + 0xa8, 90.0f32); wr(told + 0xac, 1u8); }
    let r = go();
    if tip { wr(told + 0xa8, was); }
    let state: u8 = rd(it + 0x5c);
    let mut s = ST.lock().unwrap_or_else(|e| e.into_inner());
    if before == 0 && state != 0 && s.click.take().is_some() { s.empty = true; log("[opens] opened by the stick"); }
    if tip && state != 3 {
        s.empty = false;
        if state == 4 { log("[opens] emptied"); }
    }
    if state == 0 { s.empty = false; }
    let open = matches!(state, 3 | 4);
    if open && s.open.is_none() && !matches!(before, 3 | 4) { (s.open, s.hits) = (Some(Instant::now()), 0); }
    if !open { s.open = None; }
    s.state = state;
    r
}
