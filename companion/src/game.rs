use crate::m::*;
use std::sync::OnceLock;
use windows::core::PCSTR;
use windows::Win32::System::LibraryLoader::GetModuleHandleA;

pub static EXE: OnceLock<usize> = OnceLock::new();
pub static MOD: OnceLock<usize> = OnceLock::new();
pub fn exe(rva: usize) -> usize { EXE.get().unwrap() + rva }
pub fn modv(rva: usize) -> usize { MOD.get().unwrap() + rva }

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
pub const SWEEP: usize = 0x7e6e0;
pub const UNITS: usize = 0xbbcc40;
pub const SKEL: usize = 0xc390c0;

pub unsafe fn rd<T: Copy>(a: usize) -> T { (a as *const T).read_unaligned() }
pub unsafe fn wr<T: Copy>(a: usize, v: T) { (a as *mut T).write_unaligned(v) }
pub fn alive(p: usize, n: usize) -> bool {
    #[link(name = "kernel32")]
    extern "system" { fn IsBadReadPtr(p: usize, n: usize) -> i32; }
    ok_ptr(p) && unsafe { IsBadReadPtr(p, n) == 0 }
}
pub fn alive_text(p: usize, n: usize) -> bool { alive(p & !3, n + (p & 3)) }
pub fn object(p: usize, n: usize) -> bool {
    alive(p, n) && { let v = unsafe { rd::<usize>(p) }; let g = exe(0); v > g + 0x1030000 && v < g + 0x1800000 }
}

pub fn ok_ptr(p: usize) -> bool { p > 0x10000 && p < 0x7fff_ffff_0000 && p % 4 == 0 }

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
        if gp != GAME_BUILD || mp != MOD_BUILD {
            return Err("not the builds this add-on was made for (Steam 1.0.0.7 with mod 0.9.4)".into());
        }
        let _ = EXE.set(g);
        let _ = MOD.set(m);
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
