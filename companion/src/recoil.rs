use crate::{cfg, log};
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::Mutex;

static PLAYER: AtomicUsize = AtomicUsize::new(0);
pub fn before_update(p: usize) { PLAYER.store(p, Ordering::Relaxed); }

static PEAK: Mutex<[[f32; 2]; 2]> = Mutex::new([[0.0; 2]; 2]);

pub fn scale(which: usize, p: usize, x: f32, y: f32) -> (f32, f32) {
    if p == 0 || p != PLAYER.load(Ordering::Relaxed) { return (x, y); }
    let c = cfg::get();
    let k = c.recoil;
    if c.log_gun > 0.0 {
        let mut pk = PEAK.lock().unwrap_or_else(|e| e.into_inner());
        let s = &mut pk[which];
        if x.abs() > s[0].abs() { s[0] = x; }
        if y.abs() > s[1].abs() { s[1] = y; }
        if x.abs() < 1e-4 && y.abs() < 1e-4 && (s[0] != 0.0 || s[1] != 0.0) {
            log(&format!("[recoil] {} kick peaked at up {:.4}, sideways {:.4} (the game's), given x{k:.2}",
                if which == 0 { "view" } else { "gun" }, s[0], s[1]));
            *s = [0.0; 2];
        }
    }
    if k == 1.0 { (x, y) } else { (x * k, y * k) }
}
