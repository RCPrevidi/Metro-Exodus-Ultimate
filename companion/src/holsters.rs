use crate::{cfg, climb, game::*, gun, input, knife, log};
use std::sync::Mutex;

const AREA: usize = 0x168;
const RADIUS: usize = 0x38;
const RANK: usize = 0x50;
const HANDS: usize = 0x48;
const MEDPEN: &[u8] = b"right_shoulder_medkit";
const GRIP: u16 = 0x0101;

unsafe fn medpen(list: usize) -> Option<usize> {
    let (a, b): (usize, usize) = (rd(list), rd(list + 8));
    if !ok_ptr(a) || b <= a || (b - a) % AREA != 0 || (b - a) / AREA > 64 || !alive(a, b - a) { return None; }
    (a..b).step_by(AREA).find(|z| {
        let (text, n, room): (usize, usize, usize) = (z + 8, rd(z + 0x18), rd(z + 0x20));
        if n != MEDPEN.len() { return false; }
        let text = if room < 16 { text } else { rd(text) };
        alive_text(text, n) && (0..n).all(|i| rd::<u8>(text + i) == MEDPEN[i])
    })
}

unsafe fn asks() -> bool {
    let most = cfg::get().medpen_palm;
    if most <= 0.0 || input::with(|i| i.trigger[0]) > 0.35 { return false; }
    let Some(up) = input::palm_up_left() else { return false };
    if up.clamp(-1.0, 1.0).acos().to_degrees() > most { return false; }
    !climb::hand(0).is_some_and(|h| gun::beside(h.0))
}

unsafe fn name(z: usize) -> String {
    let (n, room): (usize, usize) = (rd(z + 0x18), rd(z + 0x20));
    if n == 0 || n > 64 { return String::new(); }
    let text = if room < 16 { z + 8 } else { rd(z + 8) };
    if !alive_text(text, n) { return String::new(); }
    String::from_utf8_lossy(std::slice::from_raw_parts(text as *const u8, n)).into_owned()
}
unsafe fn tell(list: usize) {
    static TOLD: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);
    if TOLD.swap(true, std::sync::atomic::Ordering::Relaxed) { return; }
    let (a, b): (usize, usize) = (rd(list), rd(list + 8));
    if !ok_ptr(a) || b <= a || (b - a) % AREA != 0 || (b - a) / AREA > 64 || !alive(a, b - a) { return; }
    for (i, z) in (a..b).step_by(AREA).enumerate() {
        log(&format!("[areas] {i}: {} radius {:.2} rank {} hands {}", name(z), rd::<f32>(z + RADIUS), rd::<i32>(z + RANK), rd::<u32>(z + HANDS)));
    }
}

const BELT: &str = "belt_throwables";
const HIP: [&str; 3] = ["left_hip_gas_mask", "left_hip_filter", "left_hip_tape"];
unsafe fn throwables(list: usize, hand: usize, button: usize, pressed: usize, r: usize) -> usize {
    if cfg::get().throwables_at_hip <= 0.0 || button as u16 != GRIP || pressed as u8 == 0 || rd::<u8>(r + 0x38) == 0 { return r; }
    let (a, b): (usize, usize) = (rd(list), rd(list + 8));
    if !ok_ptr(a) || b <= a || (b - a) % AREA != 0 || (b - a) / AREA > 64 || !alive(a, b - a) { return r; }
    let n: usize = rd(r);
    if n >= (b - a) / AREA { return r; }
    let here = name(a + n * AREA);
    if here.starts_with(BELT) {
        wr(r + 0x38, 0u8);
        log("[throwables] none at the belt: only the knife hangs there");
    } else if hand as u8 == 1 && HIP.contains(&here.as_str()) {
        if let Some(t) = (a..b).step_by(AREA).position(|z| name(z) == BELT) {
            wr(r, t);
            log(&format!("[throwables] the right hand at the left hip ({here}): the throwable chosen"));
        }
    }
    r
}

pub unsafe fn find(list: usize, hand: usize, button: usize, pressed: usize, ask: impl Fn() -> usize) -> usize {
    let mut opened: Vec<(usize, u32)> = vec![];
    if cfg::get().throwables_at_hip > 0.0 && hand as u8 == 1 && button as u16 == GRIP && pressed as u8 != 0 {
        let (a, b): (usize, usize) = (rd(list), rd(list + 8));
        if ok_ptr(a) && b > a && (b - a) % AREA == 0 && (b - a) / AREA <= 64 && alive(a, b - a) {
            for z in (a..b).step_by(AREA).filter(|z| HIP.contains(&name(*z).as_str())) {
                let m: u32 = rd(z + HANDS);
                opened.push((z, m));
                wr(z + HANDS, m | 2);
            }
        }
    }
    let r = find_inner(list, hand, button, pressed, ask);
    for (z, m) in opened { wr(z + HANDS, m); }
    throwables(list, hand, button, pressed, r)
}
unsafe fn find_inner(list: usize, hand: usize, button: usize, pressed: usize, ask0: impl Fn() -> usize) -> usize {
    tell(list);
    let ask = || {
        let r = ask0();
        if button as u16 == GRIP && pressed as u8 != 0 {
            let z = rd::<usize>(list) + rd::<usize>(r) * AREA;
            log(&format!("[areas] {} hand grips: {}", ["left", "right"][hand as u8 as usize & 1], if rd::<u8>(r + 0x38) != 0 && alive(z, AREA) { name(z) } else { "none".into() }));
        }
        r
    };
    if button as u16 == GRIP && (knife::holds(hand as u8 as usize) || pressed as u8 != 0 && knife::takes(hand as u8 as usize)) {
        let r = ask();
        wr(r + 0x38, 0u8);
        return r;
    }
    if hand as u8 != 0 || button as u16 != GRIP || pressed as u8 == 0 || !asks() { return ask(); }
    let Some(z) = medpen(list) else { return ask() };
    let (radius, rank): (f32, i32) = (rd(z + RADIUS), rd(z + RANK));
    wr(z + RADIUS, 1000.0f32);
    wr(z + RANK, -1i32);
    let r = ask();
    wr(z + RADIUS, radius);
    wr(z + RANK, rank);
    let got = rd::<u8>(r + 0x38) != 0 && rd::<usize>(r) == (z - rd::<usize>(list)) / AREA;
    log(&format!("[medpen] palm up and grip: {}", if got { "in the hand" } else { "not now (none left, the hand is full, or a holster is nearer)" }));
    r
}

static HAD: Mutex<[u64; 2]> = Mutex::new([0; 2]);
const CAME: [usize; 2] = [0x1650, 0x1660];

pub unsafe fn looked(list: usize, out: usize) {
    let c = cfg::get();
    if c.holster_buzz >= 2.0 { return; }
    let mut had = HAD.lock().unwrap_or_else(|e| e.into_inner());
    for hand in 0..2 {
        let far = climb::tracked(hand).is_some_and(|(g, h)| ((g[0] - h[0]).powi(2) + (g[2] - h[2]).powi(2)).sqrt() > c.holster_away);
        if far { had[hand] = 0; }
        if rd::<u8>(out + CAME[hand]) != 0 {
            let n: usize = rd(list + 0xb8 + hand * 8);
            let bit = if n < 64 { 1u64 << n } else { 0 };
            if c.holster_buzz <= 0.0 || had[hand] & bit != 0 { wr(out + CAME[hand], 0u8); }
            had[hand] |= bit;
        }
        wr(out + CAME[hand] + 1, 0u8);
    }
}
