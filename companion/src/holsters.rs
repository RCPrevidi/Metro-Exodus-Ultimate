//! 8: the places on his body the mod looks at (holsters, medpen, filter, lighter ..).
//!
//! The medpen without the shoulder: the left palm up, grip, and it is in the hand. The mod asks one function which of its
//! areas a hand is in when a button goes down; for that one question the medpen's area reaches everywhere, and comes after
//! all the others. So its own rules stay (a medpen must be there, the hand must be free), and a real holster under the
//! hand still wins.
//!
//! The buzz: the mod shakes a hand when it comes to an area and again when it leaves, so arms that swing at
//! his hips rumble all the way. Here each area gives a hand one short buzz, and then none until that hand was well away
//! from his body. Another area has a buzz of its own.
use crate::{cfg, climb, game::*, gun, input, knife, log};
use std::sync::Mutex;

/// an area: 0x168 long, its name at +8
const AREA: usize = 0x168;
const RADIUS: usize = 0x38;
const RANK: usize = 0x50;
const MEDPEN: &[u8] = b"right_shoulder_medkit";
/// the grip, as the mod numbers the buttons, and "a button is asked for"
const GRIP: u16 = 0x0101;

/// the medpen's area in a list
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

/// He asks for it: the left palm turned up, the trigger not pulled (that is a climbing grip), the hand not at his gun
/// (that is the support hand's grip).
unsafe fn asks() -> bool {
    let most = cfg::get().medpen_palm;
    if most <= 0.0 || input::with(|i| i.trigger[0]) > 0.35 { return false; }
    let Some(up) = input::palm_up_left() else { return false };
    if up.clamp(-1.0, 1.0).acos().to_degrees() > most { return false; }
    !climb::hand(0).is_some_and(|h| gun::beside(h.0))
}

/// Which area is this hand in? (list, answer, the hands, which hand, the button, just pressed)
pub unsafe fn find(list: usize, hand: usize, button: usize, pressed: usize, ask: impl Fn() -> usize) -> usize {
    if button as u16 == GRIP && (knife::holds(hand as u8 as usize) || pressed as u8 != 0 && knife::takes(hand as u8 as usize)) {
        // (no area of the mod's for a hand that has the knife)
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
    // the answer: the area's number, and at +0x38 whether there is one
    let got = rd::<u8>(r + 0x38) != 0 && rd::<usize>(r) == (z - rd::<usize>(list)) / AREA;
    log(&format!("[medpen] palm up and grip: {}", if got { "in the hand" } else { "not now (none left, the hand is full, or a holster is nearer)" }));
    r
}

/// for each hand: the areas that have had their buzz, one bit each
static HAD: Mutex<[u64; 2]> = Mutex::new([0; 2]);
/// in the mod's answer for a frame, for each hand: it has come to an area, and (the next byte) left one. Each is a buzz.
const CAME: [usize; 2] = [0x1650, 0x1660];

/// After the mod has looked where his hands are (list, answer): which of the two buzzes stay.
pub unsafe fn looked(list: usize, out: usize) {
    let c = cfg::get();
    if c.holster_buzz >= 2.0 { return; }
    let mut had = HAD.lock().unwrap_or_else(|e| e.into_inner());
    for hand in 0..2 {
        // how far it is from his body, level: straight under his head, more or less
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
