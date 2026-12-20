//! 21: the two guns of the second expansion, the Stallion and Sammy, at the Aurora's workbench. The bench offers what hangs on
//! one hidden thing of the level, as far as he has found it. The campaign has neither of the two, but it has everything they
//! are made of. So a gun of the same build that hangs there is copied, by the call the bench itself makes when he leaves a gun
//! with it, and while the copy is made its class is changed. What it looks like and does the game takes from its class.
use crate::{cfg, game::*, log};
use std::collections::HashSet;
use std::sync::atomic::{AtomicU32, Ordering};
use std::sync::Mutex;
use std::time::{Duration, Instant};

/// CRC32, the game's number for a class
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
    /// its set of data, as the expansion's level names it
    data: u32,
    /// the gun of the campaign that is built like it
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
/// its class, in its data; its number; the thing it hangs on, and what hangs on it
const DATA: usize = 0x230;
const NUMBER_IN_LEVEL: usize = 0x148;
const ON: usize = 0x158;
const HANGS: usize = 0x180;
/// in a gun: what knows its parts
const FITTING: usize = 0x1038;
/// the number of a part that is none of his to choose
const NO_PART: u16 = 112;

struct S {
    next: usize,
    /// things that hold guns, gathered a piece of the level's list at a time
    found: HashSet<usize>,
    /// the next look through the level
    again: Option<Instant>,
    /// copies asked for: what they hang on (it and its number), which gun, how often
    tries: Vec<(usize, u16, usize, u32)>,
}
static ST: Mutex<Option<S>> = Mutex::new(None);
/// the copies asked for and not made yet: number, which gun
static ASKED: Mutex<Vec<(u16, usize)>> = Mutex::new(Vec::new());
/// the gun that is being made right now (its place in GUNS + 1), between "make this" and "what is it?"
static NOW: AtomicU32 = AtomicU32::new(0);
/// all the while that it is made
static MAKING: AtomicU32 = AtomicU32::new(0);

unsafe fn linked(l: usize) -> usize {
    if !alive(l, 8) { return 0; }
    let e: usize = rd(l);
    if e > 0xe0 && object(e - 0xe0, 0x400) { e - 0xe0 } else { 0 }
}
unsafe fn class(e: usize) -> u32 { let d: usize = rd(e + DATA); if alive(d, 8) { rd(d) } else { 0 } }
/// the guns that hang on it
unsafe fn guns(of: usize) -> Vec<(u32, usize)> {
    let (a, n): (usize, u16) = (rd(of + HANGS), rd(of + HANGS + 0xa));
    if n > 400 || !alive(a, n as usize * 8) { return Vec::new(); }
    (0..n as usize).filter_map(|i| { let e = linked(rd(a + i * 8)); (e != 0).then(|| (class(e), e)) }).filter(|(c, _)| KINDS.contains(c)).collect()
}

/// Their models are in the second expansion's files.
fn expansion() -> bool {
    static THERE: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
    *THERE.get_or_init(|| {
        let there = std::env::current_exe().ok().and_then(|e| Some(e.parent()?.join("patch_04_dlc1.vfs0").is_file())).unwrap_or(false);
        if !there { log("[guns] the expansion Sam's Story is not installed: no Stallion, no Sammy"); }
        there
    })
}
/// Once a frame: looks for the bench's stock, then sees to the two guns.
pub unsafe fn before_update(player: usize) {
    if cfg::get().extra_guns == 0.0 || !expansion() { return; }
    let level: usize = rd(exe(ENTITIES));
    if !alive(level, 0x18) { return; }
    let list: usize = rd(level + 0x10);
    let mut g = ST.lock().unwrap_or_else(|e| e.into_inner());
    let s = g.get_or_insert_with(|| S { next: 0, found: HashSet::new(), again: None, tries: Vec::new() });
    if s.again.is_some_and(|t| Instant::now() < t) { return; }
    const PIECE: usize = 800;
    if !alive(list + s.next * 8, PIECE.min(65535 - s.next) * 8) { return; }
    for i in s.next..(s.next + PIECE).min(65535) {
        let e: usize = rd(list + i * 8);
        if e == 0 || !object(e, 0x400) || !KINDS.contains(&class(e)) { continue; }
        let on = linked(rd(e + ON));
        if on != 0 && on != player { s.found.insert(on); }
    }
    s.next += PIECE;
    if s.next < 65535 { return; }
    // (the list itself outlives a level, so it is looked through again and again)
    (s.next, s.again) = (0, Some(Instant::now() + Duration::from_secs(5)));
    for on in std::mem::take(&mut s.found) {
        // nothing but the stock holds so many kinds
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
/// it counts as found, which is what the bench asks
unsafe fn offer(player: usize, gun: usize, name: &str) {
    let has: unsafe extern "system" fn(usize, usize) -> i32 = std::mem::transmute(exe(GUN_FOUND));
    if has(player, rd(gun + DATA)) != 0 { return; }
    let add: unsafe extern "system" fn(usize, usize) = std::mem::transmute(exe(GUN_FINDS));
    add(player, gun);
    log(&format!("[guns] {name}: the workbench offers it, and {} parts for it", parts(player, gun)));
}
/// every part that fits a gun: (its record, its name, its number, is it built in)
unsafe fn parts_of(fitting: usize) -> Vec<(usize, u32, u16, bool)> {
    let all: usize = rd(fitting + 0xa0);
    if !object(all, 0x40) { return Vec::new(); }
    let list: unsafe extern "system" fn(usize) -> usize = std::mem::transmute(rd::<usize>(rd::<usize>(all) + 8));
    let l = list(all);
    let (a, n): (usize, u16) = (rd(l), rd(l + 0xa));
    (0..n as usize).map(|i| { let d: usize = rd(a + i * 8); (d, rd(d + 0xe8), rd(d + 0xd2), rd::<u8>(d + 0x50) != 0) }).collect()
}
/// He has every part that he could choose for it. The game's "now he has this part" asks the thing it is given only for the
/// number of its part, so a stand-in will do.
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
    // asked now, made at the game's next turn
    let id = go(rd(exe(COPIER)), &from, &to, 1, 1, 0, 0);
    log(&format!("[guns] {}: number {id} is asked for, like {}", GUNS[which].name, rd::<u16>(like + NUMBER_IN_LEVEL)));
    if id != 0xffff { ASKED.lock().unwrap_or_else(|e| e.into_inner()).push((id, which)); }
}
/// The game makes a thing with this number: is it one of the copies? `out` gets the link to it.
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
    // (he "finds" it at the next look: right after a load the mod still names the player of before, which would be a crash)
    r
}
/// What a thing is (class, data) was just read from its record.
pub unsafe fn named(class: usize, data: usize) {
    let w = NOW.swap(0, Ordering::SeqCst);
    if w == 0 { return; }
    let g = &GUNS[w as usize - 1];
    if rd::<u32>(class) == g.like { wr(class, g.class); wr(data, g.data); }
}
/// It is fitted with the parts of its record (names; their count at +0xa). Those are the other gun's: the few that fit this
/// one too make no whole set, and the game goes round and round completing it. So it gets the parts that it has by itself
/// ("built in": barrel, stock, magazine, sight). `fitting` knows every part that fits the gun.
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
