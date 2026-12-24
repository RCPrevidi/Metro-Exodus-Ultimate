use crate::{cfg, game::*, log};
use std::collections::HashSet;
use std::sync::atomic::{AtomicU32, Ordering};
use std::sync::Mutex;
use std::time::{Duration, Instant};

const fn crc(s: &str) -> u32 {
    let (b, mut c, mut i) = (s.as_bytes(), !0u32, 0);
    while i < b.len() {
        c ^= b[i] as u32;
        let mut k = 0;
        while k < 8 { c = if c & 1 == 1 { c >> 1 ^ 0xedb8_8320 } else { c >> 1 }; k += 1; }
        i += 1;
    }
    !c
}
struct Gun {
    name: &'static str,
    class: u32,
    data: u32,
    like: u32,
}
const GUNS: [Gun; 2] = [
    Gun { name: "the Stallion", class: crc("WEAPON_KOLYA"), data: 0x2f18_5157, like: crc("WEAPON_REVOLVER") },
    Gun { name: "Sammy", class: crc("WEAPON_AK_SAMMY"), data: 0x10eb_47dc, like: crc("WEAPON_AK_74") },
];
const KINDS: [u32; 13] = [
    crc("WEAPON_KOLYA"), crc("WEAPON_AK_SAMMY"), crc("WEAPON_REVOLVER"), crc("WEAPON_AK_74"), crc("WEAPON_ASHOT"),
    crc("WEAPON_UBLUDOK"), crc("WEAPON_TIHAR"), crc("WEAPON_VENTIL"), crc("WEAPON_VYHLOP"), crc("WEAPON_HELSING"),
    crc("WEAPON_UBOYNICHEG"), crc("WEAPON_GATLING"), crc("WEAPON_FLAMETHROWER"),
];
const DATA: usize = 0x230;
const NUMBER_IN_LEVEL: usize = 0x148;
const ON: usize = 0x158;
const HANGS: usize = 0x180;
const FITTING: usize = 0x1038;
const NO_PART: u16 = 112;

struct S {
    next: usize,
    found: HashSet<usize>,
    again: Option<Instant>,
    tries: Vec<(usize, u16, usize, u32)>,
    slots: Slots,
    seen_in: (usize, usize),
}
static ST: Mutex<Option<S>> = Mutex::new(None);
static ASKED: Mutex<Vec<(u16, usize)>> = Mutex::new(Vec::new());
static NOW: AtomicU32 = AtomicU32::new(0);
static MAKING: AtomicU32 = AtomicU32::new(0);

unsafe fn linked(l: usize) -> usize {
    if !alive(l, 8) { return 0; }
    let e: usize = rd(l);
    if e > 0xe0 && object(e - 0xe0, 0x400) { e - 0xe0 } else { 0 }
}
unsafe fn class(e: usize) -> u32 { let d: usize = rd(e + DATA); if alive(d, 8) { rd(d) } else { 0 } }
unsafe fn guns(of: usize) -> Vec<(u32, usize)> {
    let (a, n): (usize, u16) = (rd(of + HANGS), rd(of + HANGS + 0xa));
    if n > 400 || !alive(a, n as usize * 8) { return Vec::new(); }
    (0..n as usize).filter_map(|i| { let e = linked(rd(a + i * 8)); (e != 0).then(|| (class(e), e)) }).filter(|(c, _)| KINDS.contains(c)).collect()
}

fn expansion() -> bool {
    static THERE: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
    *THERE.get_or_init(|| {
        let there = std::env::current_exe().ok().and_then(|e| Some(e.parent()?.join("patch_04_dlc1.vfs0").is_file())).unwrap_or(false);
        if !there { log("[guns] the expansion Sam's Story is not installed: no Stallion, no Sammy"); }
        there
    })
}
pub unsafe fn before_update(player: usize) {
    if cfg::get().extra_guns == 0.0 || !expansion() { return; }
    let level: usize = rd(exe(ENTITIES));
    if !alive(level, 0x18) { return; }
    let list: usize = rd(level + 0x10);
    let mut g = ST.lock().unwrap_or_else(|e| e.into_inner());
    let s = g.get_or_insert_with(|| S { next: 0, found: HashSet::new(), again: None, tries: Vec::new(), slots: Slots::new(4), seen_in: (0, 0) });
    if s.seen_in != (level, list) { s.seen_in = (level, list); s.slots.clear(); }
    if s.again.is_some_and(|t| Instant::now() < t) { return; }
    const PIECE: usize = 800;
    if !alive(list + s.next * 8, PIECE.min(65535 - s.next) * 8) { return; }
    for i in s.next..(s.next + PIECE).min(65535) {
        let e: usize = rd(list + i * 8);
        if !s.slots.check(i, e, |e| object(e, 0x400) && KINDS.contains(&class(e))) { continue; }
        let on = linked(rd(e + ON));
        if on != 0 && on != player { s.found.insert(on); }
    }
    s.next += PIECE;
    if s.next < 65535 { return; }
    s.slots.swept();
    (s.next, s.again) = (0, Some(Instant::now() + Duration::from_secs(5)));
    for on in std::mem::take(&mut s.found) {
        let all = guns(on);
        let kinds: HashSet<u32> = all.iter().map(|x| x.0).collect();
        if kinds.len() < 5 { continue; }
        for (i, g) in GUNS.iter().enumerate() {
            if let Some((_, gun)) = all.iter().find(|x| x.0 == g.class) { offer(player, *gun, g.name); continue; }
            let Some((_, like)) = all.iter().find(|x| x.0 == g.like) else { continue };
            let key = (on, rd::<u16>(on + NUMBER_IN_LEVEL));
            let t = match s.tries.iter().position(|t| (t.0, t.1, t.2) == (key.0, key.1, i)) {
                Some(n) => &mut s.tries[n],
                None => { s.tries.push((key.0, key.1, i, 0)); s.tries.last_mut().unwrap() }
            };
            t.3 += 1;
            if t.3 <= 3 { copy(*like, on, i); }
        }
    }
}
unsafe fn offer(player: usize, gun: usize, name: &str) {
    let has: unsafe extern "system" fn(usize, usize) -> i32 = std::mem::transmute(exe(GUN_FOUND));
    if has(player, rd(gun + DATA)) != 0 { return; }
    let add: unsafe extern "system" fn(usize, usize) = std::mem::transmute(exe(GUN_FINDS));
    add(player, gun);
    log(&format!("[guns] {name}: the workbench offers it, and {} parts for it", parts(player, gun)));
}
unsafe fn parts_of(fitting: usize) -> Vec<(usize, u32, u16, bool)> {
    let all: usize = rd(fitting + 0xa0);
    if !object(all, 0x40) { return Vec::new(); }
    let list: unsafe extern "system" fn(usize) -> usize = std::mem::transmute(rd::<usize>(rd::<usize>(all) + 8));
    let l = list(all);
    let (a, n): (usize, u16) = (rd(l), rd(l + 0xa));
    (0..n as usize).map(|i| { let d: usize = rd(a + i * 8); (d, rd(d + 0xe8), rd(d + 0xd2), rd::<u8>(d + 0x50) != 0) }).collect()
}
unsafe fn parts(player: usize, gun: usize) -> usize {
    let gets: unsafe extern "system" fn(usize, usize, f32, usize) -> usize = std::mem::transmute(exe(PART_GETS));
    let has = |n: u16| { let (a, c): (usize, u16) = (rd(player + 0x2580), rd(player + 0x258a)); (0..c as usize).any(|i| rd::<u16>(a + i * 24) == n) };
    let mut many = 0;
    for (d, _, n, own) in parts_of(gun + FITTING) {
        if own || n == NO_PART || has(n) { continue; }
        let it = Box::leak(Box::new([0usize; 0x120]));
        it[0x580 / 8] = exe(PART_VT);
        it[0x868 / 8] = d;
        gets(player, it.as_ptr() as usize, 0.0, 0);
        many += 1;
    }
    many
}
unsafe fn link_to(e: usize) -> usize {
    let l: usize = rd(e + 0xe0);
    if l != 0 { return l; }
    let make: unsafe extern "system" fn(usize) -> usize = std::mem::transmute(exe(LINK_MAKE));
    make(e + 0xe0)
}
unsafe fn copy(like: usize, on: usize, which: usize) {
    let (from, to) = (link_to(like), link_to(on));
    let go: unsafe extern "system" fn(usize, *const usize, *const usize, u32, u32, u32, u32) -> u16 = std::mem::transmute(exe(COPY));
    let id = go(rd(exe(COPIER)), &from, &to, 1, 1, 0, 0);
    log(&format!("[guns] {}: number {id} is asked for, like {}", GUNS[which].name, rd::<u16>(like + NUMBER_IN_LEVEL)));
    if id != 0xffff { ASKED.lock().unwrap_or_else(|e| e.into_inner()).push((id, which)); }
}
pub unsafe fn makes(id: u16, out: usize, go: impl FnOnce() -> usize) -> usize {
    let ours = {
        let mut a = ASKED.lock().unwrap_or_else(|e| e.into_inner());
        a.iter().position(|x| x.0 == id).map(|i| a.remove(i).1)
    };
    let Some(w) = ours else { return go() };
    NOW.store(w as u32 + 1, Ordering::SeqCst);
    MAKING.store(w as u32 + 1, Ordering::SeqCst);
    let r = go();
    NOW.store(0, Ordering::SeqCst);
    MAKING.store(0, Ordering::SeqCst);
    let l: usize = rd(out);
    let e = if alive(l, 8) { linked(rd(l)) } else { 0 };
    log(&format!("[guns] {}: {}", GUNS[w].name, if e != 0 && class(e) == GUNS[w].class { format!("made, {e:x}") } else { format!("NOT made ({e:x})") }));
    r
}
pub unsafe fn named(class: usize, data: usize) {
    let w = NOW.swap(0, Ordering::SeqCst);
    if w == 0 { return; }
    let g = &GUNS[w as usize - 1];
    if rd::<u32>(class) == g.like { wr(class, g.class); wr(data, g.data); }
}
pub unsafe fn fits(fitting: usize, parts: usize, go: impl FnOnce(usize) -> usize) -> usize {
    let w = MAKING.load(Ordering::SeqCst);
    if w == 0 { return go(parts); }
    let own: Vec<u32> = parts_of(fitting).iter().filter(|p| p.3).map(|p| p.1).collect();
    log(&format!("[guns] {}: {} parts of its own, {} in the record", GUNS[w as usize - 1].name, own.len(), rd::<u16>(parts + 0xa)));
    #[repr(C)]
    struct List { at: *const u32, room: u16, n: u16 }
    let l = List { at: own.as_ptr(), room: own.len() as u16, n: own.len() as u16 };
    go(&l as *const List as usize)
}
