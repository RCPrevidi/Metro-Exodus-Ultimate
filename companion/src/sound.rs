use crate::{cfg, game::*, log, m::*};
use std::sync::Mutex;

const SOUNDS: usize = 0xf18;
const IS_SHOT: usize = 0x17a0;
const VOLUME: usize = 0xbc;
const BUS: usize = 0x84;
const STATE: usize = 0xd0;

const USER: usize = 0x2570;
const FACTOR: usize = 0x2750;
const FACTOR_TO: usize = 0x27b0;
const FULL: f32 = 0.46;
static MIX: Mutex<(f32, f32)> = Mutex::new((0.0, 1.0));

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
    let room = (FULL / (st.0 * master.clamp(0.05, 1.0))).max(1.0);
    let up = k.clamp(1.0, room);
    let bus = if k > 1.0 { 1.0 / k } else { 1.0 };
    if rd::<f32>(exe(HEADROOM)) != st.0 * up { wr(exe(HEADROOM), st.0 * up); }
    if bus != st.1 { log(&format!("[sound] guns x{k}: the mix x{up:.2}, everything else x{:.2} (master volume {master:.2})", up * bus)); }
    for i in 1..24 {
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
    ours: Vec<(usize, f32, f32)>,
    told: Vec<(String, bool)>,
}
static ST: Mutex<S> = Mutex::new(S { ours: Vec::new(), told: Vec::new() });

pub unsafe fn after_play(weapon: usize, n: u32, name: usize) {
    if n > 0x60 || !ok_ptr(weapon) { return; }
    let c = cfg::get();
    let table: usize = rd(weapon + SOUNDS);
    if !ok_ptr(table) { return; }
    let shot: unsafe extern "system" fn(usize, u32) -> u32 = std::mem::transmute(rd::<usize>(rd::<usize>(weapon) + IS_SHOT));
    if shot(weapon, n) == 0 { return; }
    let s: usize = rd(table + n as usize * 0x18 + 0x10);
    if !ok_ptr(s) || rd::<usize>(s) != exe(PLAYING_VT) || rd::<u8>(s + STATE) == 3 { return; }
    let mine = len(sub(rd::<V3>(weapon + 0x130), camera().pos)) < 1.5 * crate::body::units();
    let k = if mine { c.gun_volume } else { c.gun_volume_others };
    let now: f32 = rd(s + VOLUME);
    if !now.is_finite() || !(0.0..=20.0).contains(&now) { return; }
    let mut st = ST.lock().unwrap_or_else(|e| e.into_inner());
    let own = st.ours.iter().find(|o| o.0 == s && o.2 == now).map_or(now, |o| o.1);
    let want = own * k;
    st.ours.retain(|o| o.0 != s);
    st.ours.push((s, own, want));
    if st.ours.len() > 48 { st.ours.remove(0); }
    if want != now {
        let set: unsafe extern "system" fn(usize, f32, f32) = std::mem::transmute(rd::<usize>(rd::<usize>(s) + 8));
        set(s, want, 0.0);
    }
    let word: String = if ok_ptr(name & !3) { (0..40).map(|i| rd::<u8>(name + i)).take_while(|b| (32..127).contains(b)).map(|b| b as char).collect() } else { "-".into() };
    let key = format!("{word} {n}");
    if st.told.len() < 24 && !st.told.contains(&(key.clone(), mine)) {
        log(&format!("[sound] {} shot ({key}): volume {own:.2} -> {want:.2}, bus {}", if mine { "his" } else { "another's" }, rd::<u8>(s + BUS)));
        st.told.push((key, mine));
    }
}
