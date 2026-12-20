//! 11: every quick save is a save of its own.
//!
//! The game has one file for quick saves and overwrites it. It goes on doing so (the newest is always where the game
//! without the add-on finds it), and each one is also kept as a file of its own in `Saved Games\Metro Exodus VR quick saves`.
//! The Load page has six rows: three autosaves, the quick save and one quick save for each DLC. With Steam running the
//! game reads all of them through Steam's storage, so for a DLC row that has no save the answer is a kept one: the two
//! quick saves before the newest. A real DLC save always wins. Nothing here writes to, changes or deletes a save of the
//! game's: its own calls go through as they are. The kept ones never go to Steam (100 MB for this game, 12 MB each).
use std::collections::HashMap;
use std::ffi::{c_char, c_void, CStr};
use std::path::PathBuf;
use std::sync::atomic::{AtomicUsize, Ordering::*};
use std::sync::Mutex;

use crate::{cfg, game};
use crate::log;

const STOCK: &str = "m3_quick_save";
const ROWS: [&str; 2] = ["m3_quick_save_dlc1", "m3_quick_save_dlc2"];

static STEAM: AtomicUsize = AtomicUsize::new(0);
/// Steam's own functions, by their place in its table (interface version 014)
static OLD: [AtomicUsize; 20] = [const { AtomicUsize::new(0) }; 20];
const WRITE: usize = 0;
const READ: usize = 1;
const FORGET: usize = 5;
const DELETE: usize = 6;
const EXISTS: usize = 13;
const PERSISTED: usize = 14;
const SIZE: usize = 15;
const TIME: usize = 16;

struct S {
    /// what the two rows show now
    rows: [Option<PathBuf>; 2],
    /// the last one read: the game asks for it several times
    last: Option<(PathBuf, std::sync::Arc<Vec<u8>>)>,
    off: HashMap<String, bool>,
}
static ST: Mutex<Option<S>> = Mutex::new(None);
/// the rows changed since the game made its list
static NEW: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);

fn folder() -> Option<PathBuf> {
    // tests keep theirs elsewhere
    if let Some(t) = std::env::var_os("METROVR_QUICK_SAVES") { return Some(t.into()); }
    Some(PathBuf::from(std::env::var_os("USERPROFILE")?).join("Saved Games").join("Metro Exodus VR quick saves"))
}
/// the kept ones, the newest first (their names carry the time)
fn kept() -> Vec<PathBuf> {
    let Some(d) = folder() else { return vec![] };
    let mut v: Vec<PathBuf> = std::fs::read_dir(d).into_iter().flatten().flatten().map(|e| e.path())
        .filter(|p| p.file_name().is_some_and(|n| n.to_string_lossy().starts_with("m3_quick_save_2")) && p.extension().is_none()).collect();
    v.sort();
    v.reverse();
    v
}
fn same_start(p: &PathBuf, head: &[u8], size: u64) -> bool {
    use std::io::Read;
    let mut b = vec![0u8; head.len()];
    std::fs::metadata(p).is_ok_and(|m| m.len() == size) && std::fs::File::open(p).and_then(|mut f| f.read_exact(&mut b)).is_ok() && b == head
}
/// what the rows show: the kept ones that are not the save in the game's own place, `quick_saves_skip` of them left out
unsafe fn rows() {
    let head = stock_head();
    let skip = cfg::get().quick_saves_skip as usize;
    let v: Vec<PathBuf> = kept().into_iter().filter(|p| !head.as_ref().is_some_and(|(h, n)| same_start(p, h, *n))).skip(skip).take(2).collect();
    let mut s = ST.lock().unwrap_or_else(|e| e.into_inner());
    let off = s.take().map(|s| s.off).unwrap_or_default();
    log(&format!("[saves] the two rows show {:?}", v.iter().map(|p| p.file_name().unwrap_or_default().to_string_lossy().into_owned()).collect::<Vec<_>>()));
    let mut i = v.into_iter();
    *s = Some(S { rows: [i.next(), i.next()], last: None, off });
    NEW.store(true, SeqCst);
}
/// the first bytes and the size of the game's own quick save: the header holds the time played and the date
unsafe fn stock_head() -> Option<(Vec<u8>, u64)> {
    let st = STEAM.load(Relaxed);
    let n = std::ffi::CString::new(STOCK).ok()?;
    let z = old::<unsafe extern "system" fn(usize, *const c_char) -> i32>(SIZE)(st, n.as_ptr());
    if z < 4096 { return None; }
    let mut b = vec![0u8; 4096];
    let k = old::<unsafe extern "system" fn(usize, *const c_char, *mut u8, i32) -> i32>(READ)(st, n.as_ptr(), b.as_mut_ptr(), 4096);
    (k == 4096).then_some((b, z as u64))
}
unsafe fn old<F: Copy>(i: usize) -> F {
    let a = OLD[i].load(Relaxed);
    std::mem::transmute_copy(&a)
}
unsafe fn exists_for_steam(n: *const c_char) -> bool {
    old::<unsafe extern "system" fn(usize, *const c_char) -> bool>(EXISTS)(STEAM.load(Relaxed), n)
}
/// the kept save that stands in for this name, if it is one of the two rows and has no save of its own
unsafe fn stand_in(n: *const c_char) -> Option<PathBuf> {
    if n.is_null() { return None; }
    let t = CStr::from_ptr(n).to_str().ok()?;
    let i = ROWS.iter().position(|r| t.eq_ignore_ascii_case(r))?;
    if cfg::get().quick_saves <= 0.0 || exists_for_steam(n) { return None; }
    let s = ST.lock().unwrap_or_else(|e| e.into_inner());
    let s = s.as_ref()?;
    if s.off.contains_key(ROWS[i]) { return None; }
    s.rows[i].clone().filter(|p| p.is_file())
}
fn bytes(p: &PathBuf) -> std::sync::Arc<Vec<u8>> {
    let mut s = ST.lock().unwrap_or_else(|e| e.into_inner());
    if let Some((q, b)) = s.as_ref().and_then(|s| s.last.as_ref()) { if q == p { return b.clone(); } }
    let b = std::sync::Arc::new(std::fs::read(p).unwrap_or_default());
    if let Some(s) = s.as_mut() { s.last = Some((p.clone(), b.clone())); }
    b
}
/// one more file in the folder of kept ones; never over one that is there
fn keep(data: &[u8], stamp: &str) -> std::io::Result<PathBuf> {
    use std::io::Write;
    let d = folder().ok_or(std::io::ErrorKind::NotFound)?;
    std::fs::create_dir_all(&d)?;
    let to = d.join(format!("m3_quick_save_{stamp}"));
    if to.exists() { return Ok(to); }
    let part = d.join(format!("m3_quick_save_{stamp}.part"));
    let mut f = std::fs::File::create(&part)?;
    f.write_all(data)?;
    f.sync_all()?;
    drop(f);
    std::fs::rename(&part, &to)?;
    Ok(to)
}
#[repr(C)]
#[derive(Default)]
struct SysTime { y: u16, mo: u16, _w: u16, d: u16, h: u16, mi: u16, s: u16, ms: u16 }
#[link(name = "kernel32")]
extern "system" {
    fn GetLocalTime(t: *mut SysTime);
    fn GetModuleHandleA(n: *const c_char) -> usize;
    fn GetProcAddress(m: usize, n: *const c_char) -> usize;
    fn VirtualProtect(a: usize, n: usize, p: u32, old: *mut u32) -> i32;
}
fn now() -> String {
    let mut t = SysTime::default();
    unsafe { GetLocalTime(&mut t); }
    format!("{:04}-{:02}-{:02}_{:02}-{:02}-{:02}", t.y, t.mo, t.d, t.h, t.mi, t.s)
}

unsafe extern "system" fn write(this: usize, n: *const c_char, d: *const u8, z: i32) -> bool {
    let r = old::<unsafe extern "system" fn(usize, *const c_char, *const u8, i32) -> bool>(WRITE)(this, n, d, z);
    if cfg::get().quick_saves > 0.0 && !n.is_null() && !d.is_null() && z > 4096 && CStr::from_ptr(n).to_bytes().eq_ignore_ascii_case(STOCK.as_bytes()) {
        let data = std::slice::from_raw_parts(d, z as usize).to_vec();
        let t = now();
        std::thread::spawn(move || {
            match keep(&data, &t) {
                Ok(p) => log(&format!("[saves] quick save kept as {} ({:.1} MB)", p.file_name().unwrap_or_default().to_string_lossy(), data.len() as f32 / 1e6)),
                Err(e) => log(&format!("[saves] the quick save could not be kept: {e}; the game's own is as ever")),
            }
            unsafe { rows(); }
        });
    }
    r
}
unsafe extern "system" fn read(this: usize, n: *const c_char, d: *mut u8, z: i32) -> i32 {
    if let Some(p) = stand_in(n) {
        let b = bytes(&p);
        let k = b.len().min(z.max(0) as usize);
        std::ptr::copy_nonoverlapping(b.as_ptr(), d, k);
        return k as i32;
    }
    old::<unsafe extern "system" fn(usize, *const c_char, *mut u8, i32) -> i32>(READ)(this, n, d, z)
}
/// the game gives up on a save it cannot read: a kept one is only left out until the next start
unsafe fn drop_row(n: *const c_char) -> bool {
    if stand_in(n).is_none() { return false; }
    let t = CStr::from_ptr(n).to_string_lossy().to_ascii_lowercase();
    log(&format!("[saves] the game gives up {t}: left out, the file stays"));
    if let Some(s) = ST.lock().unwrap_or_else(|e| e.into_inner()).as_mut() { s.off.insert(t, true); }
    true
}
unsafe extern "system" fn forget(this: usize, n: *const c_char) -> bool {
    drop_row(n) || old::<unsafe extern "system" fn(usize, *const c_char) -> bool>(FORGET)(this, n)
}
unsafe extern "system" fn delete(this: usize, n: *const c_char) -> bool {
    drop_row(n) || old::<unsafe extern "system" fn(usize, *const c_char) -> bool>(DELETE)(this, n)
}
unsafe extern "system" fn exists(this: usize, n: *const c_char) -> bool {
    stand_in(n).is_some() || old::<unsafe extern "system" fn(usize, *const c_char) -> bool>(EXISTS)(this, n)
}
unsafe extern "system" fn persisted(this: usize, n: *const c_char) -> bool {
    stand_in(n).is_some() || old::<unsafe extern "system" fn(usize, *const c_char) -> bool>(PERSISTED)(this, n)
}
unsafe extern "system" fn size(this: usize, n: *const c_char) -> i32 {
    match stand_in(n) {
        Some(p) => std::fs::metadata(p).map_or(0, |m| m.len() as i32),
        None => old::<unsafe extern "system" fn(usize, *const c_char) -> i32>(SIZE)(this, n),
    }
}
unsafe extern "system" fn time(this: usize, n: *const c_char) -> i64 {
    match stand_in(n) {
        Some(p) => std::fs::metadata(p).ok().and_then(|m| m.modified().ok()).and_then(|t| t.duration_since(std::time::UNIX_EPOCH).ok()).map_or(0, |d| d.as_secs() as i64),
        None => old::<unsafe extern "system" fn(usize, *const c_char) -> i64>(TIME)(this, n),
    }
}

/// One save of the game's list, made once at the start: names and levels are numbers of its string pool.
#[repr(C)]
#[derive(Clone, Copy)]
struct Entry { name: u32, level: u32, date: i64, slot: u16, there: u8, a: u8, b: u8, kind: u8, pad: [u8; 2] }
const QUICK: u8 = 5;

/// The Load page is about to be built (the game's own thread): the two rows go into its list as they are now. The game
/// reads the level and the date out of the save itself.
pub unsafe fn page() {
    if STEAM.load(Relaxed) == 0 || !NEW.swap(false, SeqCst) { return; }
    let holder: usize = game::rd(game::exe(game::SAVE_LIST));
    if !game::ok_ptr(holder) { return; }
    let list: usize = game::rd(holder + 0x20);
    if !game::ok_ptr(list) { return; }
    let intern: unsafe extern "system" fn(usize, *const c_char, u32, u16) -> u32 = std::mem::transmute(game::exe(game::INTERN));
    let look: unsafe extern "system" fn(*mut Entry, *const c_char) -> i32 = std::mem::transmute(game::exe(game::SAVE_INFO));
    let push: unsafe extern "system" fn(usize, *const Entry, usize, u8) -> usize = std::mem::transmute(game::exe(game::SAVE_PUSH));
    for r in ROWS {
        let n = std::ffi::CString::new(r).unwrap();
        if stand_in(n.as_ptr()).is_none() { continue; }
        let mut e = Entry { name: intern(game::rd(game::exe(game::STRINGS)), n.as_ptr(), r.len() as u32, 0), level: 0, date: 0, slot: 0, there: 0, a: 0, b: 0, kind: QUICK, pad: [0; 2] };
        if e.name == 0 || look(&mut e, n.as_ptr()) == 0 { log(&format!("[saves] the game cannot read {r}")); continue; }
        e.there = 1;
        let (at, count) = (game::rd::<usize>(list + 0x20), game::rd::<u16>(list + 0x2a) as usize);
        if count > 64 || (count > 0 && !game::ok_ptr(at)) { return; }
        match (0..count).map(|i| at + i * 0x18).find(|a| game::rd::<u32>(*a) == e.name) {
            Some(a) => game::wr(a, e),
            None => { push(list + 0x20, &e, 0, 0); }
        }
        log(&format!("[saves] {r} is in the Load page's list, date {}", e.date));
    }
}

/// Steam's storage, the same one the game uses. None of it: nothing is changed and the game saves as ever.
pub unsafe fn start() {
    if cfg::get().quick_saves <= 0.0 { return; }
    let st = GetModuleHandleA(c"steam_api64.dll".as_ptr());
    let f = |n: &CStr| if st == 0 { 0 } else { GetProcAddress(st, n.as_ptr()) };
    let (make, user, pipe, get) = (f(c"SteamInternal_CreateInterface"), f(c"SteamAPI_GetHSteamUser"), f(c"SteamAPI_GetHSteamPipe"), f(c"SteamAPI_ISteamClient_GetISteamRemoteStorage"));
    if make == 0 || user == 0 || pipe == 0 || get == 0 { log("[saves] no Steam: quick saves as the game makes them"); return; }
    let make: unsafe extern "system" fn(*const c_char) -> usize = std::mem::transmute(make);
    let user: unsafe extern "system" fn() -> i32 = std::mem::transmute(user);
    let pipe: unsafe extern "system" fn() -> i32 = std::mem::transmute(pipe);
    let get: unsafe extern "system" fn(usize, i32, i32, *const c_char) -> usize = std::mem::transmute(get);
    let c = make(c"SteamClient017".as_ptr());
    let r = if c == 0 { 0 } else { get(c, user(), pipe(), c"STEAMREMOTESTORAGE_INTERFACE_VERSION014".as_ptr()) };
    if r == 0 { log("[saves] Steam's storage does not answer: quick saves as the game makes them"); return; }
    let vt: usize = *(r as *const usize);
    let mut p = 0u32;
    if VirtualProtect(vt, 20 * 8, 4, &mut p) == 0 { log("[saves] Steam's table is closed: quick saves as the game makes them"); return; }
    let t: [(usize, *const c_void); 8] = [(WRITE, write as *const _), (READ, read as *const _), (FORGET, forget as *const _), (DELETE, delete as *const _), (EXISTS, exists as *const _), (PERSISTED, persisted as *const _), (SIZE, size as *const _), (TIME, time as *const _)];
    for (i, _) in t { OLD[i].store(*((vt + i * 8) as *const usize), SeqCst); }
    STEAM.store(r, SeqCst);
    // the quick save from before all this is kept as well (it is only read)
    if let Some((h, n)) = stock_head() {
        if !kept().iter().any(|p| same_start(p, &h, n)) {
            let name = std::ffi::CString::new(STOCK).unwrap();
            let mut b = vec![0u8; n as usize];
            let k = old::<unsafe extern "system" fn(usize, *const c_char, *mut u8, i32) -> i32>(READ)(r, name.as_ptr(), b.as_mut_ptr(), n as i32);
            if k as u64 == n {
                // the name says when it was found, not when it was made, unless it is the first
                match keep(&b, &now()) { Ok(p) => log(&format!("[saves] the quick save there was is kept as {:?}", p.file_name().unwrap_or_default())), Err(e) => log(&format!("[saves] not kept: {e}")) }
            }
        }
    }
    rows();
    for (i, f) in t { *((vt + i * 8) as *mut usize) = f as usize; }
    let mut q = 0u32;
    VirtualProtect(vt, 20 * 8, p, &mut q);
    log(&format!("[saves] {} quick saves kept in {}", kept().len(), folder().unwrap_or_default().display()));
}
