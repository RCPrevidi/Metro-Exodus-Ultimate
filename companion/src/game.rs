use crate::m::*;
use std::sync::OnceLock;
use windows::core::PCSTR;
use windows::Win32::System::LibraryLoader::GetModuleHandleA;

pub static EXE: OnceLock<usize> = OnceLock::new();
pub static MOD: OnceLock<usize> = OnceLock::new();
pub fn exe(rva: usize) -> usize { EXE.get().unwrap() + rva }
pub fn modv(rva: usize) -> usize { MOD.get().unwrap() + moved(build().moves, rva) }
pub fn mod_here(rva: usize) -> usize { MOD.get().unwrap() + rva }

pub struct Build {
    pub name: &'static str,
    pub stamp: (u32, u32),
    pub moves: &'static [(usize, usize, usize)],
    pub hands: Hands,
    pub throwable: Option<usize>,
    pub belt_none: Option<usize>,
    pub belt_some: Option<usize>,
    pub copies: Option<Copies>,
}
#[derive(Clone, Copy)]
pub struct Copies {
    pub list: usize,
    pub count_at: usize,
    pub step: usize,
    pub model: usize,
    pub show: usize,
    pub place: usize,
    pub belt: usize,
}
#[derive(Clone, Copy)]
pub struct Hands {
    pub step: usize,
    pub there: usize,
    pub item: usize,
    pub pose: usize,
    pub turn: usize,
    pub raw: usize,
    pub held: usize,
    pub how: usize,
    pub guns: [usize; 2],
    pub fists: usize,
    pub origin: usize,
    pub origin_set: usize,
}
pub static BUILDS: [Build; 2] = [
    Build {
        name: "0.9.4",
        stamp: (0x6b1ee28d, 0x13c1000),
        moves: &[],
        hands: Hands { step: 0xb0, there: 0x480, item: 0x498, pose: 0x4a0, turn: 0x4ac, raw: 0x4bc, held: 0x528, how: 0x529,
                       guns: [0x618, 0x678], fists: 0x6d9, origin: 0x14f8, origin_set: 0x1514 },
        throwable: Some(0x1e03),
        belt_none: None,
        belt_some: None,
        copies: None,
    },
    Build {
        name: "0.9.5",
        stamp: (0x6b2bb76b, 0x140e000),
        moves: MOVES_095,
        hands: Hands { step: 0xd0, there: 0x498, item: 0x4b0, pose: 0x4b8, turn: 0x4c4, raw: 0x4d4, held: 0x560, how: 0x561,
                       guns: [0x670, 0x6d0], fists: 0x731, origin: 0x1550, origin_set: 0x156c },
        throwable: None,
        belt_none: Some(0x311ad0),
        belt_some: Some(0x3115e0),
        copies: Some(Copies { list: 0xc831e0, count_at: 0xed3e30, step: 0x210, model: 0x10, show: 0x30abd0, place: 0x30da90, belt: 0x21d0 }),
    },
];
const MOVES_095: &[(usize, usize, usize)] = &[
    (AREA_OF, 1, 0x3a5600), (AREAS, 1, 0x3a6950), (BONE_OF, 1, 0x378800), (DRAW_ORDER, 1, 0x387a00), (DRUM, 1, 0x349f90),
    (FISTS, 1, 0x2df6e0), (FLICK, 1, 0x3713e0), (HANDLING, 1, 0x3593d0), (KICK, 1, 0x3329f0), (LIST_EMPTY, 1, 0x28bde0),
    (LISTS_EMPTY, 1, 0x287bb0), (LOCK, 1, 0x56e5a0), (UNLOCK, 1, 0x56e6c0), (ON_BODY, 1, 0x3101d0), (ON_LINE, 1, 0x2bf6d0),
    (PLACE, 1, 0x2d1c20), (SIGN, 1, 0x2b5240), (SWEEP, 1, 0x87b40), (USES, 1, 0x2b3e00), (WORN, 1, 0x311510),
    (COMPOSE, 1, 0x2af8d0), (INVERSE, 1, 0x2b0380), (crate::knife::PUNCHING, 1, 0x2b9d2a),
    (HANDS, 8, 0xece728), (crate::knife::BAG, 1, 0xece666), (MACHINES, 0x900, 0xed4878), (SKEL, 0x640, 0xc79130),
    (LISTS_LOCK, 0x50, 0xc75480), (UNITS, 4, 0xbfcc50), (TURN_SETTINGS, 8, 0xc00678), (TURN_SPEED, 4, 0xcde5c0),
    (TURN_STEPS, 4, 0xcde584), (crate::knife::KEPT, 0x458 * 32, 0xcb5d20), (crate::knife::TABLE, 13 * 0x80, 0xc82938),
    (SCOPE_LISTS[0], 0xc010, 0xe5c800), (SCOPE_LISTS[1], 0xc010, 0xe68810),
];
pub const USED: &[usize] = &[
    AREA_OF, AREAS, BONE_OF, DRAW_ORDER, DRUM, FISTS, FLICK, HANDLING, KICK, LIST_EMPTY, LISTS_EMPTY, LOCK, UNLOCK, ON_BODY,
    ON_LINE, PLACE, SIGN, SWEEP, USES, WORN, COMPOSE, INVERSE, crate::knife::PUNCHING, HANDS, crate::knife::BAG, MACHINES,
    MAG_MACHINE, MACHINES + MAG_PRESENT, SKEL, SKEL + 0x318 + 0x158, LISTS_LOCK, UNITS, TURN_SETTINGS, TURN_SPEED,
    TURN_STEPS, crate::knife::KEPT, crate::knife::RECORD, SCOPE_LISTS[0], SCOPE_LISTS[1],
];
static BUILD: OnceLock<&'static Build> = OnceLock::new();
pub fn build() -> &'static Build { BUILD.get().copied().unwrap_or(&BUILDS[0]) }
pub fn moved(moves: &[(usize, usize, usize)], rva: usize) -> usize {
    moves.iter().find(|(a, n, _)| rva >= *a && rva < a + n).map(|(a, _, b)| b + (rva - a)).unwrap_or(rva)
}
pub fn covers(moves: &[(usize, usize, usize)], rva: usize) -> bool { moves.is_empty() || moves.iter().any(|(a, n, _)| rva >= *a && rva < a + n) }

pub const CAMERA: usize = 0x1769e80;
pub const ARM_PRE_PASS: usize = 0xcff740;
pub const PLAYER_UPDATE: usize = 0x365a40;
pub const WALK_SPEED: usize = 0x375910;
pub const CTRL_PUSH: usize = 0xcd0520;
pub const CTRL_STEP: usize = 0xcd0a60;
pub const CHARACTER: usize = 0xe9fe80;
pub const VAULT_ASK: usize = 0xccfb20;
pub const SAY_OVER: usize = 0x4a70a0;
pub const SAY_ONTO: usize = 0x4a7020;
pub const GAME: usize = 0x175f9b8;
pub const DIFFICULTY: usize = 0xdba0;
pub const LEVEL: usize = 0x1870d57;
pub const BONES_DONE: usize = 0x154d80;
pub const AMMO_ROW: usize = 0x83c480;
pub const SHOP_NEW: usize = 0x9826d8;
pub const SHOP_VT: usize = 0x13c0d20;
pub const CLEAN_ASK: usize = 0x834593;
pub const SHOP_MAKE: usize = 0x70e6e0;
pub const LINK_SET: usize = 0x55690;
pub const LINK_LOOK: usize = 0x523d0;
pub const WEAPON_SOUND: usize = 0x3f7020;
pub const PLAYING_VT: usize = 0x14d0db8;
pub const MIX: usize = 0xe52290;
pub const MIXER: usize = 0x2142f40;
pub const HEADROOM: usize = 0x17096c8;
pub const BULLET_NEW: usize = 0x60d510;
pub const BULLET_OFF: usize = 0x60eb10;
pub const LOAD_PAGE: usize = 0xb3c780;
pub const GUN_KICK: usize = 0x4b4e70;
pub const SAVE_LIST: usize = 0x175f9d0;
pub const SAVE_INFO: usize = 0xad48b0;
pub const SAVE_PUSH: usize = 0x88c80;
pub const INTERN: usize = 0xab20d0;
pub const STRINGS: usize = 0x175f138;
pub const ATTACH: usize = 0x3d4920;
pub const DRAWN: usize = 0x3ea7d0;
pub const ARMBAND_VT: usize = 0x120af20;
pub const VIEW: usize = 0x366b00;
pub const LOOK: usize = 0x4abc80;
pub const NUMBER: usize = 0x354d04;
pub const PUNCH: usize = 0x36e8a0;
pub const FISTS: usize = 0x2ced40;
pub const BONE_OF: usize = 0x35c200;
pub const PART_ENDS: usize = 0x3e7660;
pub const NAME_OF: usize = 0xab20d0;
pub const NAMES: usize = 0x175f138;
pub const LOAD_MODEL: usize = 0xd7df80;
pub const DROP_MODEL: usize = 0x559a0;
pub const MIND_READ: usize = 0x662000;
pub const MIND_SAVE: usize = 0x662660;
pub const MIND_PART: usize = 0x12f13c8;
pub const RENDERER: usize = 0x2110b50;
pub const MODEL_KIND: usize = 0x14cea90;
pub const TEXTS: usize = 0x175f140;
pub const CARRY: usize = 0x629380;
pub const CRAFT_COST: usize = 0x83fa10;
pub const BATCH: usize = 0x83e910;
pub const TAKEN_APART: usize = 0x83fc50;
pub const HIT_HIM: usize = 0x369490;
pub const HIT_OTHER: usize = 0x3ce400;
pub const TAKES_OFF: usize = 0x3c53d0;
pub const ENTITIES: usize = 0x175fa08;
pub const LADDER_KIND: usize = 0x112cbb8;
pub const PLAY_AT: usize = 0xbdf010;
pub const GUN_FOUND: usize = 0x379710;
pub const GUN_FINDS: usize = 0x3795a0;
pub const PART_GETS: usize = 0x378840;
pub const PART_VT: usize = 0x11ec3d0;
pub const COPY: usize = 0xb66c60;
pub const COPIER: usize = 0x175fa28;
pub const LINK_MAKE: usize = 0x50620;
pub const MAKES: usize = 0xb1ff00;
pub const FITS: usize = 0x4032c0;
pub const READS_NAME: usize = 0x83190;
pub const SCENE: usize = 0x20f2b70;
pub const PLACE: usize = 0x2c2140;
pub const HANDS: usize = 0xe84f88;
pub const AREA_OF: usize = 0x388ba0;
pub const AREAS: usize = 0x389ef0;
pub const TURN_STEPS: usize = 0xc94f14;
pub const TURN_SPEED: usize = 0xc94f50;
pub const TURN_SETTINGS: usize = 0xbc0608;
pub const LISTS_EMPTY: usize = 0x278c30;
pub const LIST_EMPTY: usize = 0x27ce60;
pub const SCOPE_LISTS: [usize; 2] = [0xe13080, 0xe1f090];
pub const LISTS_LOCK: usize = 0xc35410;
pub const LOCK: usize = 0x548c10;
pub const UNLOCK: usize = 0x548d30;
pub const WORN: usize = 0x2feb90;
pub const ON_LINE: usize = 0x2affb0;
pub const ON_BODY: usize = 0x2fd6e0;
pub const DRAW_ORDER: usize = 0x36b2f0;
pub const USES: usize = 0x2a46f0;
pub const SIGN: usize = 0x2a5b30;
pub const FLICK: usize = 0x354e70;
pub const DRUM: usize = 0x32e860;
pub const HANDLING: usize = 0x33d460;
pub const MACHINES: usize = 0xe8b070;
pub const MAG_PRESENT: usize = 0x3e8;
pub const MAG_MACHINE: usize = 0xe8b0d0;
pub const SWEEP: usize = 0x7e6e0;
pub const UNITS: usize = 0xbbcc40;
pub const SKEL: usize = 0xc390c0;
pub const COMPOSE: usize = 0x2a04b0;
pub const INVERSE: usize = 0x2a0f60;
pub const KICK: usize = 0x3170d0;

pub unsafe fn rd<T: Copy>(a: usize) -> T { (a as *const T).read_unaligned() }
pub unsafe fn wr<T: Copy>(a: usize, v: T) { (a as *mut T).write_unaligned(v) }
pub fn alive(p: usize, n: usize) -> bool {
    #[link(name = "kernel32")]
    extern "system" { fn ReadProcessMemory(p: isize, from: usize, to: *mut u8, n: usize, got: *mut usize) -> i32; }
    const PAGE: usize = 0x1000;
    if !ok_ptr(p) { return false; }
    if n == 0 { return true; }
    let Some(end) = p.checked_add(n - 1) else { return false };
    let (mut x, mut b) = (p, 0u8);
    loop {
        if unsafe { ReadProcessMemory(-1, x, &mut b, 1, std::ptr::null_mut()) } == 0 { return false; }
        if x == end { return true; }
        x = ((x | (PAGE - 1)) + 1).min(end);
    }
}
pub fn alive_text(p: usize, n: usize) -> bool { alive(p & !3, n + (p & 3)) }
pub fn object(p: usize, n: usize) -> bool {
    alive(p, n) && { let v = unsafe { rd::<usize>(p) }; let g = exe(0); v > g + 0x1030000 && v < g + 0x1800000 }
}

pub fn ok_ptr(p: usize) -> bool { p > 0x10000 && p < 0x7fff_ffff_0000 && p % 4 == 0 }

pub struct Slots {
    seen: Vec<usize>,
    yes: Vec<bool>,
    sweep: usize,
    again: usize,
}
impl Slots {
    pub const fn new(again: usize) -> Slots { Slots { seen: Vec::new(), yes: Vec::new(), sweep: 0, again } }
    pub fn clear(&mut self) {
        self.seen.clear();
        self.yes.clear();
        self.sweep = 0;
    }
    pub fn swept(&mut self) { self.sweep += 1; }
    pub fn check(&mut self, slot: usize, p: usize, full: impl FnOnce(usize) -> bool) -> bool {
        if p == 0 { return false; }
        if self.seen.len() <= slot {
            self.seen.resize(slot + 1, 0);
            self.yes.resize(slot + 1, false);
        }
        let in_turn = (slot + self.sweep) % self.again.max(1) == 0;
        if self.seen[slot] == p && !self.yes[slot] && !in_turn { return false; }
        let v = full(p);
        self.seen[slot] = p;
        self.yes[slot] = v;
        v
    }
}

unsafe fn pe(base: usize) -> (u32, u32) {
    let nt = base + rd::<u32>(base + 0x3c) as usize;
    (rd::<u32>(nt + 8), rd::<u32>(nt + 0x50))
}
pub fn check() -> Result<(), String> {
    unsafe {
        let g = GetModuleHandleA(PCSTR::null()).map_err(|e| e.to_string())?.0 as usize;
        let m = GetModuleHandleA(PCSTR(c"MetroExodusVR.dll".as_ptr() as *const u8)).map_err(|_| "MetroExodusVR.dll is not loaded".to_string())?.0 as usize;
        let (gp, mp) = (pe(g), pe(m));
        crate::log(&format!("[build] game stamp {:08x} size {:x}, mod stamp {:08x} size {:x}", gp.0, gp.1, mp.0, mp.1));
        let b = BUILDS.iter().find(|b| b.stamp == mp);
        let Some(b) = b.filter(|_| gp == GAME_BUILD) else {
            return Err("not the builds this add-on was made for (Steam 1.0.0.7 with mod 0.9.4 or 0.9.5)".into());
        };
        if let Some(a) = USED.iter().find(|a| !covers(b.moves, **a)) {
            return Err(format!("mod {}: no place known for {a:x}", b.name));
        }
        let _ = EXE.set(g);
        let _ = MOD.set(m);
        let _ = BUILD.set(b);
        crate::log(&format!("[build] mod {}", b.name));
        Ok(())
    }
}
include!("build_ids.rs");

pub struct Skel {
    pub entity: usize,
    pub pose: usize,
    model: usize,
    pub locals: usize,
    pub locks: usize,
    bones: usize,
    remap: usize,
    n: usize,
}
#[derive(Clone, Copy)]
pub struct Bone {
    pub q: Q,
    pub p: V3,
}
impl Skel {
    pub unsafe fn named() -> usize { rd::<usize>(modv(SKEL)) }
    pub unsafe fn get() -> Option<Skel> {
        let b = modv(SKEL);
        let p = |o: usize| rd::<usize>(b + o);
        let (entity, pose, model, locals, locks) = (p(0), p(8), p(0x10), p(0x20), p(0x30));
        if ![entity, pose, model, locals, locks].iter().all(|x| ok_ptr(*x)) {
            return None;
        }
        if !object(entity, 0x1ba0) || !alive(model, 0xc0) || !alive(pose, 0x40) || !alive(locks + 0x1380, 0x10) { return None; }
        let (bones, n, remap) = (rd::<usize>(model + 0x88), rd::<u16>(model + 0xb8) as usize, rd::<usize>(model + 0xb0));
        if n != 251 || !alive(bones, 251 * 0xb0) || !alive(remap, 251 * 2) || !alive(locals, 251 * 0x30) {
            return None;
        }
        Some(Skel { entity, pose, model, locals, locks, bones, remap, n })
    }
    pub unsafe fn local(&self, bone: usize) -> Option<usize> {
        (0..self.n).find(|i| rd::<u16>(self.remap + i * 2) as usize == bone).map(|i| self.locals + i * 0x30)
    }
    pub unsafe fn parent(&self, bone: usize) -> Option<usize> {
        let p = rd::<u16>(self.bones + bone * 0xb0 + 0x2a) as usize;
        (p < self.n && p != bone).then_some(p)
    }
    pub unsafe fn under(&self, bone: usize) -> Vec<usize> {
        static KEPT: std::sync::Mutex<Vec<(usize, usize, Vec<usize>)>> = std::sync::Mutex::new(Vec::new());
        let mut k = KEPT.lock().unwrap_or_else(|e| e.into_inner());
        if let Some(x) = k.iter().find(|x| x.0 == self.bones && x.1 == bone) { return x.2.clone(); }
        let mut v = vec![];
        for i in 0..self.n {
            let (mut b, mut steps) = (i, 0);
            while let Some(p) = self.parent(b) {
                if p == bone { v.push(i); break; }
                b = p;
                steps += 1;
                if steps > 30 { break; }
            }
        }
        k.push((self.bones, bone, v.clone()));
        v
    }
    pub unsafe fn bone(&self, id: usize) -> Option<Bone> {
        let mut ids = vec![id];
        while let Some(p) = self.parent(*ids.last().unwrap()) {
            if ids.len() > 24 {
                return None;
            }
            ids.push(p);
        }
        let mut out = Bone { q: [0.0, 0.0, 0.0, 1.0], p: [0.0; 3] };
        for i in ids.into_iter().rev() {
            let a = self.local(i)?;
            let (q, p) = (rd::<Q>(a), rd::<V3>(a + 0x10));
            out.p = add(out.p, rot(out.q, p));
            out.q = chain(out.q, q);
        }
        (fin(out.p)).then_some(out)
    }
    pub unsafe fn chain_rec(&self, i: usize) -> Option<usize> {
        let a = rd::<usize>(self.model + 0x68);
        if !alive(a, 0x20) { return None; }
        let a = rd::<usize>(a + 0x18);
        if !alive(a + 0x328, 0x10) { return None; }
        let c = rd::<usize>(a + 0x328);
        (rd::<u16>(a + 0x332) as usize > i && alive(c + i * 0x40, 0x40)).then_some(c + i * 0x40)
    }
    pub unsafe fn entity_matrix(&self) -> [[f32; 4]; 4] { rd(self.entity + 0x100) }
    pub unsafe fn target_at(&self, chain: u16) -> Option<usize> {
        let (a, n) = (rd::<usize>(self.locks + 0x1380), (rd::<u16>(self.locks + 0x138a) as usize).min(8));
        if n == 0 || !alive(a, n * 0x1a0) { return None; }
        (0..n).map(|i| a + i * 0x1a0).find(|r| rd::<u16>(r + 0x170) == chain).map(|r| r + 0x70)
    }
    pub unsafe fn target(&self, chain: u16) -> Option<(f32, V3)> {
        self.target_at(chain).map(|p| (rd(p + 0x34), rd(p)))
    }
}
pub fn to_model(e: &[[f32; 4]; 4], w: V3) -> V3 {
    let d = sub(w, [e[3][0], e[3][1], e[3][2]]);
    dir_to_model(e, d)
}
pub fn dir_to_model(e: &[[f32; 4]; 4], d: V3) -> V3 {
    [0, 1, 2].map(|i| dot(d, [e[i][0], e[i][1], e[i][2]]))
}
pub struct Camera {
    pub pos: V3,
    pub fwd: V3,
    pub up: V3,
}
pub unsafe fn camera() -> Camera {
    let m: [[f32; 4]; 4] = rd(exe(CAMERA));
    let v = |i: usize| [m[i][0], m[i][1], m[i][2]];
    Camera { pos: v(0), fwd: v(1), up: v(2) }
}

#[cfg(test)]
mod tests {
    use super::*;
    extern "system" {
        fn VirtualAlloc(at: usize, n: usize, kind: u32, protect: u32) -> usize;
        fn VirtualFree(at: usize, n: usize, kind: u32) -> i32;
    }
    const RESERVE: u32 = 0x2000;
    const COMMIT: u32 = 0x1000;
    const RELEASE: u32 = 0x8000;
    const READWRITE: u32 = 0x04;
    const NOACCESS: u32 = 0x01;
    const GUARD: u32 = 0x100;

    unsafe fn pages() -> usize {
        let a = VirtualAlloc(0, 0x3000, RESERVE, NOACCESS);
        assert!(a != 0);
        VirtualAlloc(a, 0x1000, COMMIT, READWRITE);
        VirtualAlloc(a + 0x2000, 0x1000, COMMIT, READWRITE);
        a
    }

    #[test]
    fn alive_sees_readable_memory() {
        let v = vec![7u8; 0x5000];
        let p = v.as_ptr() as usize;
        assert!(alive(p, 1));
        assert!(alive(p, 0x5000));
        assert!(alive(p + 4, 0x4ff0));
        assert!(!alive(p + 3, 8) && alive_text(p + 3, 8));
    }
    #[test]
    fn alive_refuses_a_hole_anywhere_in_the_range() {
        unsafe {
            let a = pages();
            assert!(alive(a, 0x1000));
            assert!(alive(a + 0x2000, 0x1000));
            assert!(!alive(a + 0xff0, 0x20));
            assert!(!alive(a, 0x3000));
            assert!(!alive(a + 0x1800, 4));
            VirtualFree(a, 0, RELEASE);
            assert!(!alive(a, 8));
        }
    }
    #[test]
    fn alive_leaves_a_guard_page_armed() {
        unsafe {
            let a = VirtualAlloc(0, 0x1000, RESERVE | COMMIT, READWRITE | GUARD);
            assert!(a != 0);
            let _ = alive(a, 8);
            let _ = alive(a, 8);
            #[repr(C)]
            struct Info { base: usize, alloc_base: usize, alloc_protect: u32, _p: u32, size: usize, state: u32, protect: u32, kind: u32, _q: u32 }
            extern "system" { fn VirtualQuery(at: usize, out: *mut Info, n: usize) -> usize; }
            let mut i: Info = std::mem::zeroed();
            VirtualQuery(a, &mut i, std::mem::size_of::<Info>());
            assert!(i.protect & GUARD != 0, "the guard page was used up: protect {:x}", i.protect);
            VirtualFree(a, 0, RELEASE);
        }
    }
    #[test]
    fn alive_refuses_bad_pointers() {
        assert!(!alive(0, 8));
        assert!(!alive(0x8000, 8));
        assert!(!alive(0x7fff_ffff_0000, 8));
        let v = [1u8; 16];
        assert!(alive(v.as_ptr() as usize, 0));
        assert!(!alive(usize::MAX & !3, 8));
    }
}

#[cfg(test)]
mod slots_tests {
    use super::Slots;
    use std::cell::Cell;

    fn sweep(s: &mut Slots, list: &[usize], yes: usize) -> (Vec<bool>, usize) {
        let n = Cell::new(0);
        let v = list.iter().enumerate().map(|(i, p)| s.check(i, *p, |p| { n.set(n.get() + 1); p == yes })).collect();
        s.swept();
        (v, n.get())
    }

    #[test]
    fn unchanged_no_is_not_checked_again() {
        let mut s = Slots::new(16);
        let list: Vec<usize> = (1..=160).map(|i| 0x1000 * i).collect();
        let (_, first) = sweep(&mut s, &list, 0);
        assert_eq!(first, 160);
        let (_, second) = sweep(&mut s, &list, 0);
        assert_eq!(second, 10, "only the slots in turn (1 in 16)");
    }
    #[test]
    fn a_yes_is_checked_every_time_and_can_turn_no() {
        let mut s = Slots::new(16);
        let list = vec![0x1000, 0x2000, 0x3000];
        let (v, _) = sweep(&mut s, &list, 0x2000);
        assert_eq!(v, [false, true, false]);
        let (v, _) = sweep(&mut s, &list, 0);
        assert_eq!(v, [false, false, false]);
    }
    #[test]
    fn a_new_or_changed_pointer_is_always_checked() {
        let mut s = Slots::new(16);
        let (_, _) = sweep(&mut s, &[0x1000, 0x2000], 0);
        let (v, n) = sweep(&mut s, &[0x1000, 0x5000, 0x6000], 0x5000);
        assert_eq!(v, [false, true, false]);
        assert!(n >= 2);
    }
    #[test]
    fn every_slot_comes_in_turn_within_again_sweeps() {
        let mut s = Slots::new(4);
        let list = vec![0x1000; 10];
        sweep(&mut s, &list, 0);
        let mut seen = vec![false; 10];
        for _ in 0..4 {
            for (i, p) in list.iter().enumerate() { s.check(i, *p, |_| { seen[i] = true; false }); }
            s.swept();
        }
        assert!(seen.iter().all(|x| *x), "{seen:?}");
    }
    #[test]
    fn empty_slots_and_clear() {
        let mut s = Slots::new(16);
        assert!(!s.check(0, 0, |_| panic!("never checked")));
        sweep(&mut s, &[0x1000], 0);
        s.clear();
        let (_, n) = sweep(&mut s, &[0x1000], 0);
        assert_eq!(n, 1);
    }
    #[test]
    fn a_yes_that_stays_is_found_every_sweep_with_its_full_check() {
        let mut s = Slots::new(16);
        let list = vec![0x1000, 0x2000, 0x3000];
        for k in 0..20 {
            let ran = Cell::new(false);
            let v: Vec<bool> = list.iter().enumerate()
                .map(|(i, p)| s.check(i, *p, |p| { if p == 0x2000 { ran.set(true); } p == 0x2000 })).collect();
            s.swept();
            assert_eq!(v, [false, true, false], "sweep {k}");
            assert!(ran.get(), "sweep {k}: the yes was not checked again");
        }
    }
}
#[cfg(test)]
mod builds {
    use super::*;
    #[test]
    fn every_build_knows_every_address_used() {
        for b in &BUILDS {
            for a in USED { assert!(covers(b.moves, *a), "mod {}: no place for {a:x}", b.name); }
        }
    }
    #[test]
    fn the_first_build_moves_nothing() {
        for a in USED { assert_eq!(moved(BUILDS[0].moves, *a), *a); }
    }
    #[test]
    fn a_move_keeps_the_place_inside_its_region() {
        assert_eq!(moved(MOVES_095, MAG_MACHINE), 0xed4878 + 0x60);
        assert_eq!(moved(MOVES_095, MACHINES + MAG_PRESENT), 0xed4878 + MAG_PRESENT);
        assert_eq!(moved(MOVES_095, crate::knife::RECORD), 0xc82938 + 9 * 0x80);
        assert_eq!(moved(MOVES_095, SKEL + 0x318 + 0x158), 0xc79130 + 0x318 + 0x158);
        assert_eq!(moved(MOVES_095, PLACE), 0x2d1c20);
        assert!(!covers(MOVES_095, PLACE + 1));
    }
    #[test]
    fn regions_of_a_build_never_overlap() {
        for b in &BUILDS {
            for (i, (a, n, _)) in b.moves.iter().enumerate() {
                for (c, m, _) in &b.moves[i + 1..] { assert!(a + n <= *c || c + m <= *a, "mod {}: {a:x} and {c:x} overlap", b.name); }
            }
        }
    }
    #[test]
    fn builds_have_different_stamps() { assert_ne!(BUILDS[0].stamp, BUILDS[1].stamp); }
}
