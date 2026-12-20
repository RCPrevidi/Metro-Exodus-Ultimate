//! 16: time to draw the knife. Some creatures' attacks take hold of the player and start a scene (hold the button or be
//! bitten); the game calls them melee_vs_player_1 .. 5. Every creature has a switch of its own for each of its attacks.
//! Here those few are off until a creature that is after him has been close (3 m) for some seconds; away from him it starts anew; its bites, claws and
//! jumps go on as ever. Before a creature is written into a save its switches are put back.
use crate::{cfg, game::*, log, m::*};
use std::sync::Mutex;
use std::time::Instant;

const PART: usize = 0x16d0; // a part that every creature's mind has, by its table
const BODY: usize = 8;
const FOE: usize = 0xc70; // link to whom it is after
const DATA: usize = 0x1670; // its kind's data: the attacks at +0x50 (their number at +0x5a), 0xa0 each, the name first
const SWITCHES: usize = 0x2030; // (their number at +0xa), 0x60 each, the flags at +0x10, bit 0 = on
const NAME: &[u8] = b"melee_vs_player";

struct One {
    mind: usize,
    /// which of its attacks take hold of him
    grabs: Vec<usize>,
    /// near and after him since
    since: Option<Instant>,
    /// those that were switched off
    off: u64,
}
static ALL: Mutex<Vec<One>> = Mutex::new(Vec::new());
fn all() -> std::sync::MutexGuard<'static, Vec<One>> { ALL.lock().unwrap_or_else(|e| e.into_inner()) }

unsafe fn is_mind(m: usize) -> bool { object(m, 0x2160) && rd::<usize>(m + PART) == exe(MIND_PART) }
/// an interned text: the page in the top byte of its number, then its place there
pub unsafe fn named(id: u32) -> Vec<u8> {
    if id == 0 { return vec![]; }
    let page: usize = rd(exe(TEXTS) + 8 * (id >> 24) as usize);
    let t = page + (id & 0xff_ffff) as usize + 0x14;
    if !alive_text(t, 32) { return vec![]; }
    (0..32).map(|i| rd::<u8>(t + i)).take_while(|c| *c != 0).collect()
}
unsafe fn switch(m: usize, i: usize) -> Option<usize> {
    let (a, n): (usize, u16) = (rd(m + SWITCHES), rd(m + SWITCHES + 0xa));
    (i < n as usize && alive(a, (i + 1) * 0x60)).then_some(a + i * 0x60 + 0x10)
}
unsafe fn give_back(o: &mut One) {
    for i in 0..64 {
        if o.off >> i & 1 != 0 { if let Some(s) = switch(o.mind, i) { wr(s, rd::<u32>(s) | 1); } }
    }
    o.off = 0;
}

/// A creature's mind has just been read from the level or a save.
pub unsafe fn born(m: usize) {
    let mut l = all();
    l.retain(|o| o.mind != m && is_mind(o.mind));
    if !is_mind(m) { return; }
    let d: usize = rd(m + DATA);
    if !alive(d, 0x60) { return; }
    let (a, n): (usize, u16) = (rd(d + 0x50), rd(d + 0x5a));
    let n = if n > 64 || !alive(a, n as usize * 0xa0) { 0 } else { n };
    let grabs: Vec<usize> = (0..n as usize).filter(|i| named(rd(a + i * 0xa0)).starts_with(NAME)).collect();
    { l.push(One { mind: m, grabs, since: None, off: 0 }); }
}
/// It is about to be written into a save.
pub unsafe fn saved(m: usize) {
    if let Some(o) = all().iter_mut().find(|o| o.mind == m) { if is_mind(m) { give_back(o); } }
}

/// The creatures no further than `far` from a place (game units), alive or dead.
pub unsafe fn near(at: V3, far: f32) -> Vec<usize> {
    all().iter().filter(|o| is_mind(o.mind)).map(|o| rd::<usize>(o.mind + BODY))
        .filter(|b| object(*b, 0x900) && len(sub(rd(b + 0x130), at)) < far).collect()
}
/// Is this a creature or a human?
pub unsafe fn is_one(e: usize) -> bool { all().iter().any(|o| is_mind(o.mind) && rd::<usize>(o.mind + BODY) == e) }
/// 1 = unhurt, not over 0 = dead
pub unsafe fn health(e: usize) -> f32 { rd(e + 0x388) }
/// Where its bones are in the world.
pub unsafe fn bones(e: usize) -> Vec<V3> {
    let part: usize = rd(e + 0x140);
    if !alive(part, 0x138) { return vec![]; }
    let sk: usize = rd(part + 0x130);
    if !alive(sk, 0xc0) { return vec![]; }
    let (a, n): (usize, u16) = (rd(sk + 0x78), rd(sk + 0xb8));
    if n == 0 || n > 400 || !alive(a, n as usize * 0x90) { return vec![]; }
    let m: [[f32; 4]; 4] = rd(e + 0x100);
    (0..n as usize).map(|i| {
        let b: [f32; 12] = rd(a + i * 0x90);
        std::array::from_fn(|j| m[0][j] * b[3] + m[1][j] * b[7] + m[2][j] * b[11] + m[3][j])
    }).filter(|p: &V3| fin(*p)).collect()
}

/// Once a frame.
pub unsafe fn before_update(player: usize) {
    let wait = cfg::get().grab_wait;
    let u = crate::body::units();
    let at: V3 = rd(player + 0x130);
    let mut l = all();
    l.retain(|o| is_mind(o.mind));
    for o in l.iter_mut() {
        if o.grabs.is_empty() { continue; }
        let body: usize = rd(o.mind + BODY);
        if !object(body, 0x140) { continue; }
        let d = len(sub(rd(body + 0x130), at)) / u;
        let link: usize = rd(o.mind + FOE);
        let after = alive(link, 8) && rd::<usize>(link) == player + 0xe0;
        if after && d < cfg::get().grab_near {
            if o.since.is_none() {
                o.since = Some(Instant::now());
                log(&format!("[grab] a creature is after him, {d:.1} m: no grab for {wait} s"));
            }
        } else if d > cfg::get().grab_near + 3.0 { o.since = None; }
        let free = !crate::damage::safe() && (wait <= 0.0 || o.since.is_some_and(|t| t.elapsed().as_secs_f32() >= wait));
        if free {
            if o.off != 0 { give_back(o); if o.since.is_some_and(|t| t.elapsed().as_secs_f32() < wait + 0.1) { log("[grab] it may grab him now"); } }
        } else if o.since.is_some() || d < 30.0 {
            for i in o.grabs.clone() {
                if let Some(s) = switch(o.mind, i) {
                    let f: u32 = rd(s);
                    if f & 1 != 0 { wr(s, f & !1); o.off |= 1 << i; }
                }
            }
        } else if o.off != 0 { give_back(o); }
    }
}
