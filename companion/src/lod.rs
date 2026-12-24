use crate::{cfg, game::*, log};
use std::sync::Mutex;

const ENTRIES: [(usize, &[u8]); 5] = [
    (0x16e68c8, b"r_lod_pfade_start\0"),
    (0x16e6a68, b"r_lod_pfade_end\0"),
    (0x16e6ad8, b"r_lod_discard\0"),
    (0x16e6a38, b"r_glodswitch_1\0"),
    (0x16e63e8, b"r_glodswitch_2\0"),
];
const FIGHTS: u32 = 3;

#[derive(Clone, Copy, Debug, PartialEq)]
struct Track {
    base: Option<f32>,
    wrote: Option<f32>,
    changed: u32,
    off: bool,
}
const NEW: Track = Track { base: None, wrote: None, changed: 0, off: false };

struct S { t: [Track; 5], checked: Option<bool>, told: u32 }
static ST: Mutex<S> = Mutex::new(S { t: [NEW; 5], checked: None, told: 0 });

pub fn switch_px(base: f32, distance: f32) -> f32 {
    if !(base.is_finite() && distance.is_finite()) || distance <= 0.0 { return base; }
    base / distance
}

fn step(t: &mut Track, now: f32, k: f32) -> Result<Option<f32>, ()> {
    if t.off { return Ok(None); }
    if t.wrote != Some(now) {
        if t.wrote.is_some() {
            t.changed += 1;
            if t.changed > FIGHTS { t.off = true; return Err(()); }
        }
        t.base = Some(now);
    }
    let want = switch_px(t.base.unwrap_or(now), k);
    t.wrote = Some(want);
    Ok((want != now).then_some(want))
}

pub unsafe fn before_update() {
    let k = cfg::get().draw_distance;
    let mut s = ST.lock().unwrap_or_else(|e| e.into_inner());
    let ok = *s.checked.get_or_insert_with(|| {
        let good = ENTRIES.iter().all(|(e, name)| {
            let n: usize = rd(exe(*e));
            alive_text(n, name.len()) && (0..name.len()).all(|i| rd::<u8>(n + i) == name[i]) && rd::<usize>(exe(e + 0x10)) == exe(e + 0x20)
        });
        if !good { log("[lod] the game's LOD values are not where they were: draw_distance does nothing"); }
        good
    });
    if !ok { return; }
    for (i, (e, name)) in ENTRIES.iter().enumerate() {
        let name = String::from_utf8_lossy(&name[..name.len() - 1]);
        let now: f32 = rd(exe(e + 0x20));
        let was = s.t[i];
        match step(&mut s.t[i], now, k) {
            Err(()) => log(&format!("[lod] the game keeps changing {name} itself ({now}): left to the game")),
            Ok(Some(w)) => {
                wr(exe(e + 0x20), w);
                if s.told < 12 {
                    s.told += 1;
                    let why = if was.wrote.is_some() && was.wrote != Some(now) { " (the game changed it: that is the base now)" } else { "" };
                    log(&format!("[lod] {name} {now} -> {w} px (draw_distance {k}){why}"));
                }
            }
            Ok(None) => {}
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn one_is_the_games_own() {
        assert_eq!(switch_px(48.0, 1.0), 48.0);
        let mut t = NEW;
        assert_eq!(step(&mut t, 48.0, 1.0), Ok(None));
        assert_eq!(step(&mut t, 48.0, 1.0), Ok(None));
    }
    #[test]
    fn farther_by_k_is_the_size_over_k() {
        assert_eq!(switch_px(48.0, 1.5), 32.0);
        assert_eq!(switch_px(2.0, 2.0), 1.0);
        assert_eq!(switch_px(16.0, 0.5), 32.0);
    }
    #[test]
    fn nonsense_leaves_the_game_alone() {
        assert_eq!(switch_px(32.0, 0.0), 32.0);
        assert_eq!(switch_px(32.0, -2.0), 32.0);
        assert_eq!(switch_px(32.0, f32::NAN), 32.0);
        assert_eq!(switch_px(f32::INFINITY, 1.5), f32::INFINITY);
    }
    #[test]
    fn written_once_and_held_and_back_when_one() {
        let mut t = NEW;
        assert_eq!(step(&mut t, 48.0, 1.5), Ok(Some(32.0)));
        assert_eq!(step(&mut t, 32.0, 1.5), Ok(None));
        assert_eq!(step(&mut t, 32.0, 2.0), Ok(Some(24.0)));
        assert_eq!(step(&mut t, 24.0, 1.0), Ok(Some(48.0)));
        assert_eq!(t.changed, 0);
    }
    #[test]
    fn a_change_of_the_games_is_the_new_base() {
        let mut t = NEW;
        step(&mut t, 48.0, 1.5).unwrap();
        assert_eq!(step(&mut t, 60.0, 1.5), Ok(Some(40.0)));
        assert_eq!(step(&mut t, 40.0, 1.5), Ok(None));
        assert_eq!(t.changed, 1);
    }
    #[test]
    fn a_game_that_keeps_changing_it_is_left_alone() {
        let (mut t, mut now, mut writes) = (NEW, 48.0f32, 0);
        let mut gave_up = false;
        for _ in 0..50 {
            match step(&mut t, now, 1.5) {
                Ok(Some(w)) => { writes += 1; now = w * 0.4; }
                Ok(None) => {}
                Err(()) => gave_up = true,
            }
        }
        assert!(gave_up);
        assert_eq!(writes, FIGHTS + 1);
        assert_eq!(step(&mut t, 3.0, 1.5), Ok(None));
    }
}
