//! 7 - more loot: a table of the game's own, looked at once a second, changed only when it is exactly what it should be.
use crate::{cfg, craft::readable, game::*, log};
use std::sync::Mutex;
use std::time::Instant;

/// the loot factors in a difficulty level's record, 128 = 1: everything without one of its own (bullets), chemicals, metal,
/// the bullets in a weapon found
const FACTORS: [usize; 4] = [0x0c, 0x10, 0x14, 0x16];
struct S {
    at: Option<Instant>,
    table: usize,
    /// the game's own values, and what stands there now
    own: Vec<[u16; 4]>,
    put: Vec<[u16; 4]>,
    said: &'static str,
}
static ST: Mutex<S> = Mutex::new(S { at: None, table: 0, own: Vec::new(), put: Vec::new(), said: "" });

pub unsafe fn before_update(player: usize) {
    if !Skel::get().is_some_and(|k| k.entity == player) { return; }
    let mut s = ST.lock().unwrap_or_else(|e| e.into_inner());
    if s.at.is_some_and(|t| t.elapsed().as_secs_f32() < 1.0) { return; }
    s.at = Some(Instant::now());
    if let Err(e) = loot(&mut s) {
        if s.said != e { log(&format!("[loot] left alone: {e}")); s.said = e; }
    }
}
unsafe fn loot(s: &mut S) -> Result<(), &'static str> {
    let game: usize = rd(exe(GAME));
    if !readable(game + DIFFICULTY, 16) { return Err("no game record"); }
    let (table, n, level): (usize, u16, u8) = (rd(game + DIFFICULTY), rd(game + DIFFICULTY + 10), rd(exe(LEVEL)));
    if n == 0 || n > 16 || level as u16 >= n || !readable(table, n as usize * 0x40) { return Err("the difficulty table is not as expected"); }
    let now: Vec<[u16; 4]> = (0..n as usize).map(|k| FACTORS.map(|o| rd(table + k * 0x40 + o))).collect();
    if s.table != table || now != s.put {
        // first seen, or read in again by the game: these are its own
        if now.iter().flatten().any(|v| *v > 128 * 16) { return Err("loot factors out of range"); }
        s.table = table;
        s.own = now.clone();
    }
    let f = cfg::get().loot;
    let want: Vec<[u16; 4]> = s.own.iter().map(|r| r.map(|v| (v as f32 * f).round().min(60000.0) as u16)).collect();
    if want != now {
        for (k, r) in want.iter().enumerate() { for (j, o) in FACTORS.iter().enumerate() { wr(table + k * 0x40 + o, r[j]); } }
        let show = |r: [u16; 4]| r.map(|v| v as f32 / 128.0);
        log(&format!("[loot] x{f}: level {level} of {n}: bullets, chemicals, metal, from weapons {:?} -> {:?}", show(s.own[level as usize]), show(want[level as usize])));
    }
    s.put = want;
    Ok(())
}
