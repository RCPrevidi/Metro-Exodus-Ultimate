//! Where things are in MetroExodus.exe (Steam 1.0.0.7) and MetroExodusVR.dll 0.9.4. Version-locked: `check` refuses
//! anything else, and then the add-on does nothing.
use crate::m::*;
use std::sync::OnceLock;
use windows::core::PCSTR;
use windows::Win32::System::LibraryLoader::GetModuleHandleA;

pub static EXE: OnceLock<usize> = OnceLock::new();
pub static MOD: OnceLock<usize> = OnceLock::new();
pub fn exe(rva: usize) -> usize { EXE.get().unwrap() + rva }
pub fn modv(rva: usize) -> usize { MOD.get().unwrap() + rva }

// the game
pub const CAMERA: usize = 0x1769e80; // position, then forward (x axis of rows): 4 rows of 4
pub const ARM_PRE_PASS: usize = 0xcff740;
pub const PLAYER_UPDATE: usize = 0x365a40;
pub const WALK_SPEED: usize = 0x375910; // (player, ..) -> the speed he walks at
pub const CTRL_PUSH: usize = 0xcd0520; // (controller, out, wish, launch speed) -> what the body gets
pub const CTRL_STEP: usize = 0xcd0a60;
pub const CHARACTER: usize = 0xe9fe80; // the character object's own update, before each physics step
pub const VAULT_ASK: usize = 0xccfb20; // (controller): the game's own vault is decided here; the yes lands at +0x4f8
pub const SAY_OVER: usize = 0x4a70a0; // (player, phase 1..4, a high edge, a long way): tells the level's scripts he vaults over
pub const SAY_ONTO: usize = 0x4a7020; // (player, phase 1..4, a high edge): the same for climbing onto
pub const GAME: usize = 0x175f9b8; // -> the game's main record
pub const DIFFICULTY: usize = 0xdba0; // in it: the difficulty levels' table (address, then room and count as two u16 at +8)
pub const LEVEL: usize = 0x1870d57; // the level played, one byte
pub const BONES_DONE: usize = 0x154d80; // (bone ids, locals, matrices, count): the last step on the final matrices
pub const AMMO_ROW: usize = 0x83c480; // (row, window): lists the ammunition on a crafting page's row
pub const SHOP_NEW: usize = 0x9826d8; // a shop inventory is made
pub const SHOP_VT: usize = 0x13c0d20;
pub const CLEAN_ASK: usize = 0x834593; // in the weapon page's builder: `cmp eax, 4` (the shop is a workbench) puts CLEAN on the page
pub const SHOP_MAKE: usize = 0x70e6e0; // (first, end): empty entries
pub const LINK_SET: usize = 0x55690; // (link, what it has, what it gets)
pub const LINK_LOOK: usize = 0x523d0; // (link): finds its entity
pub const WEAPON_SOUND: usize = 0x3f7020; // (weapon, number, ..): starts one of a weapon's sounds
pub const PLAYING_VT: usize = 0x14d0db8; // the table of a playing sound
pub const MIX: usize = 0xe52290; // (mixer, ..): its update, works out the buses' volumes
pub const MIXER: usize = 0x2142f40; // the mixer itself
pub const HEADROOM: usize = 0x17096c8; // the game's s_master_headroom, 0.45; not kept in its settings file
pub const BULLET_NEW: usize = 0x60d510; // (room for it, from, along, weapon's data, ammunition's, ..): a bullet
pub const BULLET_OFF: usize = 0x60eb10; // (bullet): adds the shooter's speed, starts the tracer
pub const LOAD_PAGE: usize = 0xb3c780; // builds the rows of the Load page
pub const SAVE_LIST: usize = 0x175f9d0; // -> +0x20 the list's owner, the list at its +0x20 (pointer, u16 room, u16 count)
pub const SAVE_INFO: usize = 0xad48b0; // (entry, file name): level and date out of the save
pub const SAVE_PUSH: usize = 0x88c80; // (list, entry): one more
pub const INTERN: usize = 0xab20d0; // (pool, text, length, 0): its number
pub const STRINGS: usize = 0x175f138;
pub const ATTACH: usize = 0x3d4920; // (thing, time, its world matrix): the place of a thing that hangs on an entity
pub const DRAWN: usize = 0x3ea7d0; // (a thing, out): hands out the matrix it is drawn with in first person (+0x7d8, doubles)
pub const ARMBAND_VT: usize = 0x120af20; // the armband on the left forearm; the watch hangs on it
pub const VIEW: usize = 0x366b00; // (player, ..): his view for a frame; the mod takes the stick's turn in here
pub const LOOK: usize = 0x4abc80; // (player, seconds, ..): in it, the frame's turn
pub const NUMBER: usize = 0x354d04; // (item): how many of it he carries
pub const PUNCH: usize = 0x36e8a0; // (player): the blow of his quick attack, from his eyes
pub const FISTS: usize = 0x2ced40; // mod: (hands, out: 0x48 bytes for each, the first says closed)
pub const BONE_OF: usize = 0x35c200; // mod: (out: number, found at +2, skeleton, name)
pub const PART_ENDS: usize = 0x3e7660; // (the first-person part of a thing he carries): it is taken down, its model with it
pub const NAME_OF: usize = 0xab20d0; // (its table, text, length, 0) -> the number of a name
pub const NAMES: usize = 0x175f138;
pub const LOAD_MODEL: usize = 0xd7df80; // (renderer, out, name, 0*, kind, 0*): a model by its name; kind 3 = one of its own
pub const DROP_MODEL: usize = 0x559a0; // (where it is kept, model), when nobody uses it any more
pub const MIND_READ: usize = 0x662000; // (a creature's mind, reader, version): read from the level or a save
pub const MIND_SAVE: usize = 0x662660; // (mind, ..): written into a save
pub const MIND_PART: usize = 0x12f13c8;
pub const RENDERER: usize = 0x2110b50;
pub const MODEL_KIND: usize = 0x14cea90; // the table of a model that can be drawn
pub const TEXTS: usize = 0x175f140; // the pages of interned texts
pub const CARRY: usize = 0x629380; // (inventory, item): how many of it may be carried, by the suit or else the item's own
pub const CRAFT_COST: usize = 0x83fa10; // (three numbers out, .., window, link to the item, ..): what a craft costs (its neighbour 83fc50: what taking it apart gives)
pub const BATCH: usize = 0x83e910; // (item): how many pieces one go makes, sells or takes apart
pub const TAKEN_APART: usize = 0x83fc50; // (three numbers out, player, window, link to the item, ..): what taking one batch apart gives
pub const HIT_HIM: usize = 0x369490; // (player, hit): everything that hurts him
pub const HIT_OTHER: usize = 0x3ce400; // (an entity's health, at +0x380 in it, hit): everything that hurts anybody
pub const TAKES_OFF: usize = 0x3c53d0; // (an entity's health, hit, the number): the last step, takes it off
pub const ENTITIES: usize = 0x175fa08; // -> the level; at its +0x10 the list of its entities, 65535 places
pub const LADDER_KIND: usize = 0x112cbb8; // a ladder's table
pub const PLAY_AT: usize = 0xbdf010; // (entity, the number of a sound's name, who hears it, a word for the log): plays it there
pub const GUN_FOUND: usize = 0x379710; // (player, a gun's data): has he found this class of gun?
pub const GUN_FINDS: usize = 0x3795a0; // (player, gun): now he has
pub const PART_GETS: usize = 0x378840; // (player, a part, its wear, 0): he owns it
pub const PART_VT: usize = 0x11ec3d0; // a part's table as an item
pub const COPY: usize = 0xb66c60; // (the copier, link to a thing, link to what it shall hang on, how many, 1, 0, 0) -> the number the copy gets
pub const COPIER: usize = 0x175fa28;
pub const LINK_MAKE: usize = 0x50620; // (a thing's +0xe0): the link to it
pub const MAKES: usize = 0xb1ff00; // (level, version, out: link, on what, where, record, .., number, ..): a thing out of a record
pub const FITS: usize = 0x4032c0; // (a gun's parts, their names, .., ..): fits them
pub const READS_NAME: usize = 0x83190; // (version, out: class, out: data, ..): the start of a record
pub const SCENE: usize = 0x20f2b70; // -> the physics scene
// the mod
pub const PLACE: usize = 0x2c2140; // (hands, out pose, item, current pose): an item's pose from the hands on it
pub const HANDS: usize = 0xe84f88; // -> its hands
pub const AREA_OF: usize = 0x388ba0; // (list, answer, hands, which, button, pressed): the area on his body a hand is in
pub const AREAS: usize = 0x389ef0; // (list, answer, hands): where his hands are, once a frame; comings and goings
pub const TURN_STEPS: usize = 0xc94f14; // snap turns waiting, a whole number, + or -
pub const TURN_SPEED: usize = 0xc94f50; // the smooth turn's speed, radians a second
pub const TURN_SETTINGS: usize = 0xbc0608; // -> +0x1c the snap turn's angle, degrees
pub const LISTS_EMPTY: usize = 0x278c30; // (): empties the eyes' lists of the textures they drew to, at a frame's start
pub const LIST_EMPTY: usize = 0x27ce60; // (list): empties one
pub const SCOPE_LISTS: [usize; 2] = [0xe13080, 0xe1f090]; // the scope's two, the third of three pairs
pub const LISTS_LOCK: usize = 0xc35410;
pub const LOCK: usize = 0x548c10; // (lock): 0 = taken
pub const UNLOCK: usize = 0x548d30;
pub const WORN: usize = 0x2feb90; // (a thing on his body, worn, put aside): its frame
pub const ON_LINE: usize = 0x2affb0; // (answer: up to 8, their number at +0x40; player, from, to): who is on a line
pub const ON_BODY: usize = 0x2fd6e0; // (a thing on his body, its item or 0): draws it
pub const DRAW_ORDER: usize = 0x36b2f0; // (model, part of the body, place .., number): draws it
pub const USES: usize = 0x2a46f0; // (its state, answer, the two hands, ..): which hand uses what it is at
pub const SIGN: usize = 0x2a5b30; // (the hand for "use", for a takedown twice, .., ..): what the sign beside a thing names
pub const FLICK: usize = 0x354e70; // (gun in hand, its hand, told): was it flicked, 1 open, 2 shut
pub const DRUM: usize = 0x32e860; // (drum or barrels, out, what it is told, ..): its step, state at +0x5c
pub const SWEEP: usize = 0x7e6e0; // (scene*, out, from, radius, direction, length, filter)
pub const UNITS: usize = 0xbbcc40; // game units in a real metre (the player's world scale)
pub const SKEL: usize = 0xc390c0; // its record of the player's skeleton

pub unsafe fn rd<T: Copy>(a: usize) -> T { (a as *const T).read_unaligned() }
pub unsafe fn wr<T: Copy>(a: usize, v: T) { (a as *mut T).write_unaligned(v) }
/// May these bytes be read? For what another part of the game may have thrown away: while a level goes, the mod still
/// names the old player for a moment and a jump of the physics asks for them, which would be a crash. A few
/// nanoseconds when they are there; never VirtualQuery here (it walks the whole heap block).
pub fn alive(p: usize, n: usize) -> bool {
    #[link(name = "kernel32")]
    extern "system" { fn IsBadReadPtr(p: usize, n: usize) -> i32; }
    ok_ptr(p) && unsafe { IsBadReadPtr(p, n) == 0 }
}
/// `alive` for text, which may lie anywhere
pub fn alive_text(p: usize, n: usize) -> bool { alive(p & !3, n + (p & 3)) }
/// an object of the game's: its first word points into the game's own tables
pub fn object(p: usize, n: usize) -> bool {
    alive(p, n) && { let v = unsafe { rd::<usize>(p) }; let g = exe(0); v > g + 0x1030000 && v < g + 0x1800000 }
}

pub fn ok_ptr(p: usize) -> bool { p > 0x10000 && p < 0x7fff_ffff_0000 && p % 4 == 0 }

unsafe fn pe(base: usize) -> (u32, u32) {
    let nt = base + rd::<u32>(base + 0x3c) as usize;
    (rd::<u32>(nt + 8), rd::<u32>(nt + 0x50)) // time stamp, size of image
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

/// The player's skeleton as the mod found it.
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
    /// the local transform's address of a bone id
    pub unsafe fn local(&self, bone: usize) -> Option<usize> {
        (0..self.n).find(|i| rd::<u16>(self.remap + i * 2) as usize == bone).map(|i| self.locals + i * 0x30)
    }
    pub unsafe fn parent(&self, bone: usize) -> Option<usize> {
        let p = rd::<u16>(self.bones + bone * 0xb0 + 0x2a) as usize;
        (p < self.n && p != bone).then_some(p)
    }
    /// every bone below one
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
    /// a bone in the model's space, from the local transforms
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
    /// the address of a hand's IK target position (world)
    pub unsafe fn target_at(&self, chain: u16) -> Option<usize> {
        let (a, n) = (rd::<usize>(self.locks + 0x1380), (rd::<u16>(self.locks + 0x138a) as usize).min(8));
        if n == 0 || !alive(a, n * 0x1a0) { return None; }
        (0..n).map(|i| a + i * 0x1a0).find(|r| rd::<u16>(r + 0x170) == chain).map(|r| r + 0x70)
    }
    /// the hands' IK targets now: weight and world position of chain 2 (left) and 3 (right)
    pub unsafe fn target(&self, chain: u16) -> Option<(f32, V3)> {
        self.target_at(chain).map(|p| (rd(p + 0x34), rd(p)))
    }
}
/// world -> model space of an entity matrix (rows = axes, then the position)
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
