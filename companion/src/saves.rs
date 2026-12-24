use std::collections::HashMap;
use std::ffi::{c_char, c_void, CStr};
use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering::*};
use std::sync::Mutex;
use std::time::{Duration, Instant};

use crate::{cfg, game, input};
use crate::log;

const STOCK: &str = "m3_quick_save";
const AUTOS: [&str; 3] = ["m3_auto_save", "m3_auto_save1", "m3_auto_save2"];
const ROWS: [&str; 2] = ["m3_quick_save_dlc1", "m3_quick_save_dlc2"];
const KEPT_QUICK: &str = "m3_quick_save_";
const KEPT_AUTO: &str = "m3_auto_save_";
const HOLD: Duration = Duration::from_millis(1000);
const AFTER_PAGE: Duration = Duration::from_secs(60);
const WHOLE: i32 = 1 << 20;

static STEAM: AtomicUsize = AtomicUsize::new(0);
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
    rows: [Option<PathBuf>; 2],
    last: Option<(PathBuf, std::sync::Arc<Vec<u8>>)>,
    off: HashMap<String, bool>,
}
static ST: Mutex<Option<S>> = Mutex::new(None);
static NEW: AtomicBool = AtomicBool::new(false);
static PAGE: AtomicUsize = AtomicUsize::new(0);
static OPENED: Mutex<Option<Instant>> = Mutex::new(None);
static HELD: Mutex<Option<(Instant, bool)>> = Mutex::new(None);

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Kind { Quick, Auto }

fn kept_name(n: &str) -> Option<(Kind, &str)> {
    let (k, t) = if let Some(t) = n.strip_prefix(KEPT_QUICK) { (Kind::Quick, t) } else { (Kind::Auto, n.strip_prefix(KEPT_AUTO)?) };
    let ok = t.len() >= 19 && t.as_bytes()[..19].iter().enumerate().all(|(i, c)| match i { 4 | 7 | 13 | 16 => *c == b'-', 10 => *c == b'_', _ => c.is_ascii_digit() });
    (ok && !t.contains('.')).then_some((k, t))
}
fn newest_first(names: &[String]) -> Vec<String> {
    let mut v: Vec<&String> = names.iter().filter(|n| kept_name(n).is_some()).collect();
    v.sort_by(|a, b| kept_name(b).map(|x| x.1).cmp(&kept_name(a).map(|x| x.1)).then(b.cmp(a)));
    v.into_iter().cloned().collect()
}
fn past_limits(names: &[String], auto: usize, quick: usize) -> Vec<String> {
    let (mut a, mut q) = (0, 0);
    newest_first(names).into_iter().filter(|n| {
        let (c, lim) = match kept_name(n) { Some((Kind::Auto, _)) => { a += 1; (a, auto) } _ => { q += 1; (q, quick) } };
        lim > 0 && c > lim
    }).collect()
}
fn page_start(n: usize, p: usize) -> usize { (2 * p).min(n.saturating_sub(2)) }
fn next_page(n: usize, p: usize) -> usize { if 2 * (p + 1) >= n { 0 } else { p + 1 } }

fn folder() -> Option<PathBuf> {
    if let Some(t) = std::env::var_os("METROVR_QUICK_SAVES") { return Some(t.into()); }
    Some(PathBuf::from(std::env::var_os("USERPROFILE")?).join("Saved Games").join("Metro Exodus VR quick saves"))
}
fn names_in(d: &PathBuf) -> Vec<String> {
    std::fs::read_dir(d).into_iter().flatten().flatten().filter(|e| e.path().is_file()).filter_map(|e| e.file_name().to_str().map(String::from)).collect()
}
fn kept() -> Vec<PathBuf> {
    let Some(d) = folder() else { return vec![] };
    newest_first(&names_in(&d)).into_iter().map(|n| d.join(n)).collect()
}
fn trim() {
    let Some(d) = folder() else { return };
    let c = cfg::get();
    for n in past_limits(&names_in(&d), c.autosaves_kept as usize, c.quick_saves_kept as usize) {
        match std::fs::remove_file(d.join(&n)) {
            Ok(()) => log(&format!("[saves] {n} deleted: older than the {} autosaves / {} quick saves kept", c.autosaves_kept, c.quick_saves_kept)),
            Err(e) => log(&format!("[saves] {n} not deleted: {e}")),
        }
    }
}
fn same_start(p: &PathBuf, head: &[u8], size: u64) -> bool {
    use std::io::Read;
    let mut b = vec![0u8; head.len()];
    std::fs::metadata(p).is_ok_and(|m| m.len() == size) && std::fs::File::open(p).and_then(|mut f| f.read_exact(&mut b)).is_ok() && b == head
}
unsafe fn candidates() -> Vec<PathBuf> {
    let heads: Vec<(Vec<u8>, u64)> = std::iter::once(STOCK).chain(AUTOS).filter_map(|n| unsafe { head(n) }).collect();
    let skip = cfg::get().quick_saves_skip as usize;
    kept().into_iter().filter(|p| !heads.iter().any(|(h, n)| same_start(p, h, *n))).skip(skip).collect()
}
unsafe fn rows() {
    let v = candidates();
    let page = PAGE.load(SeqCst);
    let at = page_start(v.len(), page);
    let two: Vec<PathBuf> = v[at.min(v.len())..].iter().take(2).cloned().collect();
    let mut s = ST.lock().unwrap_or_else(|e| e.into_inner());
    let old = s.take();
    let want = [two.first().cloned(), two.get(1).cloned()];
    if let Some(o) = old {
        if o.rows == want { *s = Some(o); return; }
    }
    log(&format!("[saves] page {} of {}: the two rows show {:?}", page + 1, v.len().div_ceil(2).max(1),
        two.iter().map(|p| p.file_name().unwrap_or_default().to_string_lossy().into_owned()).collect::<Vec<_>>()));
    *s = Some(S { rows: want, last: None, off: HashMap::new() });
    NEW.store(true, SeqCst);
}
unsafe fn head(name: &str) -> Option<(Vec<u8>, u64)> {
    let st = STEAM.load(Relaxed);
    let n = std::ffi::CString::new(name).ok()?;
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
fn keep(data: &[u8], prefix: &str, stamp: &str) -> std::io::Result<PathBuf> {
    use std::io::Write;
    let d = folder().ok_or(std::io::ErrorKind::NotFound)?;
    std::fs::create_dir_all(&d)?;
    let mut to = d.join(format!("{prefix}{stamp}"));
    for k in 1..10 {
        match std::fs::metadata(&to) {
            Ok(m) if m.len() == data.len() as u64 => return Ok(to),
            Ok(_) => to = d.join(format!("{prefix}{stamp}_{k}")),
            Err(_) => break,
        }
    }
    let part = d.join(format!("{prefix}{stamp}.part"));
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
    fn FileTimeToLocalFileTime(from: *const u64, to: *mut u64) -> i32;
    fn FileTimeToSystemTime(from: *const u64, to: *mut SysTime) -> i32;
    fn GetModuleHandleA(n: *const c_char) -> usize;
    fn GetProcAddress(m: usize, n: *const c_char) -> usize;
    fn VirtualProtect(a: usize, n: usize, p: u32, old: *mut u32) -> i32;
}
fn stamp(t: &SysTime) -> String { format!("{:04}-{:02}-{:02}_{:02}-{:02}-{:02}", t.y, t.mo, t.d, t.h, t.mi, t.s) }
fn now() -> String {
    let mut t = SysTime::default();
    unsafe { GetLocalTime(&mut t); }
    stamp(&t)
}
fn local(unix: i64) -> Option<String> {
    if unix <= 0 { return None; }
    let ft = (unix as u64 + 11_644_473_600) * 10_000_000;
    let (mut l, mut t) = (0u64, SysTime::default());
    unsafe { (FileTimeToLocalFileTime(&ft, &mut l) != 0 && FileTimeToSystemTime(&l, &mut t) != 0).then(|| stamp(&t)) }
}
fn kind_of(n: &[u8]) -> Option<&'static str> {
    if n.eq_ignore_ascii_case(STOCK.as_bytes()) { return Some(KEPT_QUICK); }
    AUTOS.iter().any(|a| n.eq_ignore_ascii_case(a.as_bytes())).then_some(KEPT_AUTO)
}

unsafe extern "system" fn write(this: usize, n: *const c_char, d: *const u8, z: i32) -> bool {
    let r = old::<unsafe extern "system" fn(usize, *const c_char, *const u8, i32) -> bool>(WRITE)(this, n, d, z);
    let prefix = if n.is_null() { None } else { kind_of(CStr::from_ptr(n).to_bytes()) };
    if let Some(prefix) = prefix.filter(|_| cfg::get().quick_saves > 0.0 && !d.is_null() && z > 4096) {
        let data = std::slice::from_raw_parts(d, z as usize).to_vec();
        let t = now();
        std::thread::spawn(move || {
            match keep(&data, prefix, &t) {
                Ok(p) => log(&format!("[saves] {} kept as {} ({:.1} MB)", if prefix == KEPT_AUTO { "autosave" } else { "quick save" }, p.file_name().unwrap_or_default().to_string_lossy(), data.len() as f32 / 1e6)),
                Err(e) => log(&format!("[saves] could not be kept: {e}; the game's own is as ever")),
            }
            trim();
            PAGE.store(0, SeqCst);
            unsafe { rows(); }
        });
    }
    r
}
unsafe extern "system" fn read(this: usize, n: *const c_char, d: *mut u8, z: i32) -> i32 {
    if z > WHOLE { *OPENED.lock().unwrap_or_else(|e| e.into_inner()) = None; }
    if let Some(p) = stand_in(n) {
        let b = bytes(&p);
        let k = b.len().min(z.max(0) as usize);
        std::ptr::copy_nonoverlapping(b.as_ptr(), d, k);
        return k as i32;
    }
    old::<unsafe extern "system" fn(usize, *const c_char, *mut u8, i32) -> i32>(READ)(this, n, d, z)
}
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

fn x_is_ours(opened: Option<Instant>, now: Instant) -> bool { opened.is_some_and(|t| now.saturating_duration_since(t) < AFTER_PAGE) }

pub unsafe fn x_button(down: bool) -> bool {
    if STEAM.load(Relaxed) == 0 || cfg::get().quick_saves <= 0.0 { return false; }
    let now = Instant::now();
    let opened = *OPENED.lock().unwrap_or_else(|e| e.into_inner());
    let ours = x_is_ours(opened, now);
    {
        let mut h = HELD.lock().unwrap_or_else(|e| e.into_inner());
        if !down { *h = None; return ours; }
        let (since, done) = *h.get_or_insert((now, false));
        if done || now - since < HOLD || !ours { return ours; }
        *h = Some((since, true));
    }
    let p = next_page(candidates().len(), PAGE.load(SeqCst));
    PAGE.store(p, SeqCst);
    if p == 0 { input::pulse(0, 0.8, 300); } else { input::pulse(0, 0.5, 60); }
    rows();
    true
}

#[repr(C)]
#[derive(Clone, Copy)]
struct Entry { name: u32, level: u32, date: i64, slot: u16, there: u8, a: u8, b: u8, kind: u8, pad: [u8; 2] }
const QUICK: u8 = 5;

pub unsafe fn page() {
    if STEAM.load(Relaxed) == 0 { return; }
    *OPENED.lock().unwrap_or_else(|e| e.into_inner()) = Some(Instant::now());
    if !NEW.swap(false, SeqCst) { return; }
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

pub unsafe fn start() {
    if cfg::get().quick_saves <= 0.0 { return; }
    let st = GetModuleHandleA(c"steam_api64.dll".as_ptr());
    let f = |n: &CStr| if st == 0 { 0 } else { GetProcAddress(st, n.as_ptr()) };
    let (make, user, pipe, get) = (f(c"SteamInternal_CreateInterface"), f(c"SteamAPI_GetHSteamUser"), f(c"SteamAPI_GetHSteamPipe"), f(c"SteamAPI_ISteamClient_GetISteamRemoteStorage"));
    if make == 0 || user == 0 || pipe == 0 || get == 0 { log("[saves] no Steam: saves as the game makes them"); return; }
    let make: unsafe extern "system" fn(*const c_char) -> usize = std::mem::transmute(make);
    let user: unsafe extern "system" fn() -> i32 = std::mem::transmute(user);
    let pipe: unsafe extern "system" fn() -> i32 = std::mem::transmute(pipe);
    let get: unsafe extern "system" fn(usize, i32, i32, *const c_char) -> usize = std::mem::transmute(get);
    let c = make(c"SteamClient017".as_ptr());
    let r = if c == 0 { 0 } else { get(c, user(), pipe(), c"STEAMREMOTESTORAGE_INTERFACE_VERSION014".as_ptr()) };
    if r == 0 { log("[saves] Steam's storage does not answer: saves as the game makes them"); return; }
    let vt: usize = *(r as *const usize);
    let mut p = 0u32;
    if VirtualProtect(vt, 20 * 8, 4, &mut p) == 0 { log("[saves] Steam's table is closed: saves as the game makes them"); return; }
    let t: [(usize, *const c_void); 8] = [(WRITE, write as *const _), (READ, read as *const _), (FORGET, forget as *const _), (DELETE, delete as *const _), (EXISTS, exists as *const _), (PERSISTED, persisted as *const _), (SIZE, size as *const _), (TIME, time as *const _)];
    for (i, _) in t { OLD[i].store(*((vt + i * 8) as *const usize), SeqCst); }
    STEAM.store(r, SeqCst);
    for name in std::iter::once(STOCK).chain(AUTOS) {
        let Some((h, n)) = head(name) else { continue };
        if kept().iter().any(|p| same_start(p, &h, n)) { continue; }
        let cname = std::ffi::CString::new(name).unwrap();
        let mut b = vec![0u8; n as usize];
        let k = old::<unsafe extern "system" fn(usize, *const c_char, *mut u8, i32) -> i32>(READ)(r, cname.as_ptr(), b.as_mut_ptr(), n as i32);
        if k as u64 != n { continue; }
        let when = local(old::<unsafe extern "system" fn(usize, *const c_char) -> i64>(TIME)(r, cname.as_ptr())).unwrap_or_else(now);
        let prefix = kind_of(name.as_bytes()).unwrap_or(KEPT_QUICK);
        match keep(&b, prefix, &when) { Ok(p) => log(&format!("[saves] {name} from before is kept as {:?}", p.file_name().unwrap_or_default())), Err(e) => log(&format!("[saves] {name} not kept: {e}")) }
    }
    trim();
    rows();
    for (i, f) in t { *((vt + i * 8) as *mut usize) = f as usize; }
    let mut q = 0u32;
    VirtualProtect(vt, 20 * 8, p, &mut q);
    log(&format!("[saves] {} saves kept in {}", kept().len(), folder().unwrap_or_default().display()));
}

#[cfg(test)]
mod tests {
    use super::*;
    fn s(v: &[&str]) -> Vec<String> { v.iter().map(|x| x.to_string()).collect() }

    #[test]
    fn only_our_kept_names_count() {
        assert_eq!(kept_name("m3_auto_save_2026-12-22_03-20-00"), Some((Kind::Auto, "2026-12-22_03-20-00")));
        assert_eq!(kept_name("m3_quick_save_2026-12-22_03-20-00_1"), Some((Kind::Quick, "2026-12-22_03-20-00_1")));
        for n in ["m3_auto_save", "m3_auto_save1", "m3_auto_save2", "m3_quick_save", "m3_quick_save_dlc1",
                  "m3_quick_save_2026-12-22_03-20-00.part", "m3_quick_save_2026-12-22", "notes.txt", "m3_auto_save_2026_12_22_03_20_00"] {
            assert_eq!(kept_name(n), None, "{n}");
        }
    }
    #[test]
    fn both_kinds_sorted_by_time_newest_first() {
        let v = newest_first(&s(&["m3_quick_save_2026-12-21_10-00-00", "m3_auto_save_2026-12-22_01-00-00", "x.txt",
            "m3_auto_save_2026-12-21_09-00-00", "m3_quick_save_2026-12-22_01-00-00_1", "m3_quick_save_2026-12-22_02-00-00"]));
        assert_eq!(v, s(&["m3_quick_save_2026-12-22_02-00-00", "m3_quick_save_2026-12-22_01-00-00_1", "m3_auto_save_2026-12-22_01-00-00",
            "m3_quick_save_2026-12-21_10-00-00", "m3_auto_save_2026-12-21_09-00-00"]));
    }
    #[test]
    fn past_the_limits_are_the_oldest_of_each_kind() {
        let mut v = vec![];
        for h in 0..30 { v.push(format!("m3_auto_save_2026-12-22_{h:02}-00-00")); }
        for h in 0..8 { v.push(format!("m3_quick_save_2026-12-21_{h:02}-30-00")); }
        v.push("m3_auto_save1".into());
        let mut gone = past_limits(&v, 25, 5);
        gone.sort();
        let mut want: Vec<String> = (0..5).map(|h| format!("m3_auto_save_2026-12-22_{h:02}-00-00")).collect();
        want.extend((0..3).map(|h| format!("m3_quick_save_2026-12-21_{h:02}-30-00")));
        want.sort();
        assert_eq!(gone, want);
        assert!(past_limits(&v, 0, 0).is_empty());
        assert!(past_limits(&v, 30, 8).is_empty());
        assert_eq!(past_limits(&v, 0, 7), s(&["m3_quick_save_2026-12-21_00-30-00"]));
    }
    #[test]
    fn pages_of_two_and_the_last_never_alone() {
        assert_eq!(page_start(5, 0), 0);
        assert_eq!(page_start(5, 1), 2);
        assert_eq!(page_start(5, 2), 3);
        assert_eq!(page_start(1, 0), 0);
        assert_eq!(page_start(0, 3), 0);
        let mut p = 0;
        let mut seen = vec![p];
        for _ in 0..3 { p = next_page(5, p); seen.push(p); }
        assert_eq!(seen, vec![0, 1, 2, 0]);
        assert_eq!(next_page(2, 0), 0);
        assert_eq!(next_page(0, 0), 0);
        assert_eq!(next_page(4, 1), 0);
    }
    #[test]
    fn x_is_ours_only_for_a_minute_after_the_load_page() {
        let t = Instant::now();
        assert!(!x_is_ours(None, t));
        assert!(x_is_ours(Some(t), t));
        assert!(x_is_ours(Some(t), t + Duration::from_secs(59)));
        assert!(!x_is_ours(Some(t), t + Duration::from_secs(60)));
        assert!(!x_is_ours(Some(t), t + Duration::from_secs(3600)));
    }
    #[test]
    fn every_kept_one_is_on_some_page() {
        for n in 0..40 {
            let (mut p, mut got) = (0, vec![false; n]);
            for _ in 0..n + 2 {
                let a = page_start(n, p);
                for g in got.iter_mut().take((a + 2).min(n)).skip(a) { *g = true; }
                p = next_page(n, p);
            }
            assert!(got.iter().all(|x| *x), "{n}");
        }
    }
}
