//! A sound file of his own, played on the PC's normal output (the same one that Virtual Desktop sends to the headset).
//! Plain WAV, 16 bit. Read once and kept; a file that is changed is read again.
use crate::{cfg, log};
use std::sync::Mutex;
use std::time::SystemTime;

struct Kept { name: &'static str, stamp: Option<SystemTime>, loud: f32, data: Option<&'static [u8]> }
static KEPT: Mutex<Vec<Kept>> = Mutex::new(Vec::new());

/// the samples made louder or softer; the file's own header stays
fn louder(mut d: Vec<u8>, k: f32) -> Result<Vec<u8>, &'static str> {
    if d.len() < 44 || &d[0..4] != b"RIFF" || &d[8..12] != b"WAVE" { return Err("not a WAV file"); }
    let (mut at, mut bits, mut kind) = (12, 0, 0);
    while at + 8 <= d.len() {
        let n = u32::from_le_bytes(d[at + 4..at + 8].try_into().unwrap()) as usize;
        let body = at + 8;
        if &d[at..at + 4] == b"fmt " && body + 16 <= d.len() {
            kind = u16::from_le_bytes([d[body], d[body + 1]]);
            bits = u16::from_le_bytes([d[body + 14], d[body + 15]]);
        }
        if &d[at..at + 4] == b"data" {
            if kind != 1 && kind != 0xfffe || bits != 16 { return Err("not 16 bit PCM (save it as a 16 bit WAV)"); }
            let end = (body + n).min(d.len());
            for s in d[body..end].chunks_exact_mut(2) {
                let v = i16::from_le_bytes([s[0], s[1]]) as f32 * k;
                s.copy_from_slice(&(v.clamp(-32768.0, 32767.0) as i16).to_le_bytes());
            }
            return Ok(d);
        }
        at = body + n + (n & 1);
    }
    Err("no sound in it")
}
/// False when there is no such file.
pub fn play(name: &'static str, loud: f32) -> bool {
    let Some(path) = cfg::dir().map(|d| d.join(name)) else { return false };
    let stamp = std::fs::metadata(&path).and_then(|m| m.modified()).ok();
    let mut l = KEPT.lock().unwrap_or_else(|e| e.into_inner());
    if !l.iter().any(|k| k.name == name && k.stamp == stamp && k.loud == loud) {
        let data = stamp.and_then(|_| std::fs::read(&path).ok()).and_then(|d| match louder(d, loud) {
            Ok(d) => { log(&format!("[sound] {name}: his own file")); Some(&*d.leak()) }
            Err(e) => { log(&format!("[sound] {name}: {e}; the game's own is used")); None }
        });
        l.retain(|k| k.name != name);
        l.push(Kept { name, stamp, loud, data });
    }
    let Some(d) = l.iter().find(|k| k.name == name).and_then(|k| k.data) else { return false };
    #[link(name = "winmm")]
    extern "system" { fn PlaySoundA(what: *const u8, module: usize, flags: u32) -> i32; }
    // asynchronous, no default sound, from memory (kept for good, so it may still be playing)
    let ok = unsafe { PlaySoundA(d.as_ptr(), 0, 0x1 | 0x2 | 0x4) != 0 };
    if cfg::get().log_knife > 0.0 { log(&format!("[sound] {name}{}", if ok { "" } else { ": not played" })); }
    ok
}
