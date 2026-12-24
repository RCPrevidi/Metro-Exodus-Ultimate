use crate::{cfg, game::*, log};
use std::sync::Mutex;
use std::time::Instant;

static CLICK: Mutex<Option<Instant>> = Mutex::new(None);
const WAIT: f32 = 0.3;

pub fn click() { *CLICK.lock().unwrap_or_else(|e| e.into_inner()) = Some(Instant::now()); }

unsafe fn name(def: usize) -> String {
    let (t, n): (usize, usize) = (rd(def), rd(def + 8));
    if (1..64).contains(&n) && alive_text(t, n) { String::from_utf8_lossy(std::slice::from_raw_parts(t as *const u8, n)).into() } else { "?".into() }
}

pub unsafe fn before(w: usize, s: usize) {
    let mut c = CLICK.lock().unwrap_or_else(|e| e.into_inner());
    let Some(t) = *c else { return };
    if t.elapsed().as_secs_f32() > WAIT { *c = None; return; }
    if cfg::get().click_drops <= 0.0 || !alive(s + 0x38, 8) || !alive(w + 0x18d0, 8) { return; }
    let def: usize = rd(s + 0x38);
    if !alive(def, 0x10) { return; }
    *c = None;
    let (m, present) = (modv(MAG_MACHINE), modv(MACHINES + MAG_PRESENT));
    if crate::opens::opens(def) { return; }
    let (have, state, out): (u8, u8, u8) = (rd(present), rd(m + 0x5c), rd(w + 0x18d3));
    if have == 0 || state != 0 || out != 0 {
        log(&format!("[drops] {}: no magazine to let go (machine {have}, state {state}, out {out})", name(def)));
        return;
    }
    wr(m + 0x5e, 1u8);
    log(&format!("[drops] {}: the magazine let go by the stick", name(def)));
}
