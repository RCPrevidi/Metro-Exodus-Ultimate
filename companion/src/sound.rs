//! 9 - louder guns. The game plays every sound of a weapon through one function, by number, and asks the weapon itself
//! whether that number is a shot. A playing sound has its own volume; times its bus it goes into a limiter, and shots fill
//! that already: a louder one comes out the same (measured: x0.5, x1 and x5 all at 0.42 of full). Only what comes
//! after the limiter makes a shot louder: the master volume and a fixed 0.45 of headroom. So the headroom goes up, every
//! bus goes down by the factor, and the shots get the factor themselves: they alone end up louder.
use crate::{cfg, game::*, log, m::*};
use std::sync::Mutex;

/// the weapon's sounds, 0x18 each, the playing one at +0x10
const SOUNDS: usize = 0xf18;
const IS_SHOT: usize = 0x17a0;
/// where its volume is going (the live one, at +0xb0, is drawn to it and may not be written)
const VOLUME: usize = 0xbc;
const BUS: usize = 0x84;
/// 3 = over
const STATE: usize = 0xd0;

// the mixer: 24 buses, the first is the master
const USER: usize = 0x2570; // what the player set
const FACTOR: usize = 0x2750; // one of three more factors. The other two are written into the save file: never touch those
const FACTOR_TO: usize = 0x27b0; // where it is drawn to
const FULL: f32 = 0.46; // headroom * master at which a burst just stays under full scale
static MIX: Mutex<(f32, f32)> = Mutex::new((0.0, 1.0)); // the game's own headroom, the bus factor put in now

/// Before the mixer works out its volumes, every time.
pub unsafe fn before_mix(m: usize) {
    if m != exe(MIXER) { return; }
    let k = cfg::get().gun_volume;
    let mut st = MIX.lock().unwrap_or_else(|e| e.into_inner());
    if st.0 == 0.0 {
        let h: f32 = rd(exe(HEADROOM));
        if !(0.05..=1.0).contains(&h) { return; }
        st.0 = h;
    }
    let master: f32 = rd(m + USER);
    // as loud as fits; the rest of the factor the others give up
    let room = (FULL / (st.0 * master.clamp(0.05, 1.0))).max(1.0);
    let up = k.clamp(1.0, room);
    let bus = if k > 1.0 { 1.0 / k } else { 1.0 };
    if rd::<f32>(exe(HEADROOM)) != st.0 * up { wr(exe(HEADROOM), st.0 * up); }
    if bus != st.1 { log(&format!("[sound] guns x{k}: the mix x{up:.2}, everything else x{:.2} (master volume {master:.2})", up * bus)); }
    for i in 1..24 {
        // 5 is no bus of its own: the mixer multiplies it in a second time for flat sounds
        if i == 5 { continue; }
        for o in [FACTOR, FACTOR_TO] {
            let a = m + o + i * 4;
            let v: f32 = rd(a);
            if v == st.1 && v != bus { wr(a, bus); }
        }
    }
    st.1 = bus;
}

struct S {
    /// the sounds made louder: which, what it was, what it is now. An automatic keeps one sound for the whole burst.
    ours: Vec<(usize, f32, f32)>,
    told: Vec<(String, bool)>,
}
static ST: Mutex<S> = Mutex::new(S { ours: Vec::new(), told: Vec::new() });

/// After sound `n` of `weapon` was started.
pub unsafe fn after_play(weapon: usize, n: u32, name: usize) {
    if n > 0x60 || !ok_ptr(weapon) { return; }
    let c = cfg::get();
    let table: usize = rd(weapon + SOUNDS);
    if !ok_ptr(table) { return; }
    let shot: unsafe extern "system" fn(usize, u32) -> u32 = std::mem::transmute(rd::<usize>(rd::<usize>(weapon) + IS_SHOT));
    if shot(weapon, n) == 0 { return; }
    let s: usize = rd(table + n as usize * 0x18 + 0x10);
    if !ok_ptr(s) || rd::<usize>(s) != exe(PLAYING_VT) || rd::<u8>(s + STATE) == 3 { return; }
    // in his hands, or somebody else's
    let mine = len(sub(rd::<V3>(weapon + 0x130), camera().pos)) < 1.5 * crate::body::units();
    let k = if mine { c.gun_volume } else { c.gun_volume_others };
    // (the buses are down by the same factor)
    let now: f32 = rd(s + VOLUME);
    if !now.is_finite() || !(0.0..=20.0).contains(&now) { return; }
    let mut st = ST.lock().unwrap_or_else(|e| e.into_inner());
    let own = st.ours.iter().find(|o| o.0 == s && o.2 == now).map_or(now, |o| o.1);
    let want = own * k;
    st.ours.retain(|o| o.0 != s);
    st.ours.push((s, own, want));
    if st.ours.len() > 48 { st.ours.remove(0); }
    if want != now {
        // the sound's own call: volume, over how many seconds
        let set: unsafe extern "system" fn(usize, f32, f32) = std::mem::transmute(rd::<usize>(rd::<usize>(s) + 8));
        set(s, want, 0.0);
    }
    // told once per kind of shot
    let word: String = if ok_ptr(name & !3) { (0..40).map(|i| rd::<u8>(name + i)).take_while(|b| (32..127).contains(b)).map(|b| b as char).collect() } else { "-".into() };
    let key = format!("{word} {n}");
    if st.told.len() < 24 && !st.told.contains(&(key.clone(), mine)) {
        log(&format!("[sound] {} shot ({key}): volume {own:.2} -> {want:.2}, bus {}", if mine { "his" } else { "another's" }, rd::<u8>(s + BUS)));
        st.told.push((key, mine));
    }
}
