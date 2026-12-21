//! 6 - every bullet can be made in the backpack. A crafting page shows what its shop inventory holds (at most 24 entries,
//! each a link to a stock item hidden in the level), through rows; the ammunition row is told "only steel balls, arrows".
//! The backpack's inventory simply has no bullets: it gets the entries the workbench's has, and the row shows them all.
use crate::{cfg, game::*, log};
use std::sync::Mutex;

/// the shop inventories made so far, this level's and older ones
static SHOPS: Mutex<Vec<usize>> = Mutex::new(Vec::new());
/// the row switched to "all" here: the window outlives a level, its stock does not
/// (the row, how many types its own list names)
static OURS: Mutex<(usize, u16)> = Mutex::new((0, 0));
const ENTRY: usize = 0xd0;
const MAX: usize = 24;

pub fn made(shop: usize) {
    let mut s = SHOPS.lock().unwrap_or_else(|e| e.into_inner());
    s.retain(|x| *x != shop);
    s.push(shop);
    if s.len() > 64 { s.remove(0); }
}
/// Is this memory there? Asked by reading a byte of every page through Windows: 2 microseconds. Not by VirtualQuery: that walks the
/// whole block the address is in, 6 ms for 2 GB, and the game's heap is larger (measured: a 25 ms stall every second).
pub unsafe fn readable(a: usize, n: usize) -> bool {
    extern "system" { fn ReadProcessMemory(p: isize, from: usize, to: *mut u8, n: usize, got: *mut usize) -> i32; }
    if !ok_ptr(a) || n == 0 { return false; }
    let (mut x, end, mut b) = (a, a + n - 1, 0u8);
    loop {
        if ReadProcessMemory(-1, x, &mut b, 1, std::ptr::null_mut()) == 0 { return false; }
        if x == end { return true; }
        x = ((x | 0xfff) + 1).min(end);
    }
}
/// its entries (the first one's address, how many), when it is one that still lives
unsafe fn entries(shop: usize) -> Option<(usize, usize)> {
    if !readable(shop, 0x14b8) || rd::<usize>(shop) != exe(SHOP_VT) { return None; }
    let n = rd::<u16>(shop + 0xd8 + 0x1380) as usize;
    (n <= MAX && rd::<u32>(shop + 0x1460) as usize == n).then_some((shop + 0xd8, n))
}
/// The stock item of an entry: its entity (looked up by the engine on first use).
unsafe fn item(entry: usize) -> Option<usize> {
    let look: unsafe extern "system" fn(usize) -> usize = std::mem::transmute(exe(LINK_LOOK));
    look(entry + 0x28);
    let r: usize = rd(entry + 0x28);
    if !ok_ptr(r) { return None; }
    let o: usize = rd(r);
    ok_ptr(o).then(|| o - 0xe0)
}
/// The kind of ammunition an entity is.
unsafe fn ammo(entity: usize) -> Option<u32> {
    let i = entity + 0x580;
    if !ok_ptr(rd(entity)) { return None; }
    // as the row asks: the entity's item part, then its ammunition type (-1: none)
    let as_item: unsafe extern "system" fn(usize) -> usize = std::mem::transmute(rd::<usize>(rd::<usize>(entity) + 0x860));
    let p = as_item(entity);
    if p != i || !ok_ptr(rd(p)) { return None; }
    let kind: unsafe extern "system" fn(usize) -> i32 = std::mem::transmute(rd::<usize>(rd::<usize>(p) + 0x380));
    let k = kind(p);
    (k >= 0 && k < 64).then_some(k as u32)
}

/// Kinds that are no ammunition though the game counts them so: money, and the three materials
const NOT_AMMO: [u32; 4] = [5, 13, 14, 15];

/// How many of an item he may carry: the game asks one function, whatever suit he wears. Only the answer is changed, so
/// nothing of it gets into a save.
pub unsafe fn carry(inventory: usize, item: usize, most: u32) -> u32 {
    let f = cfg::get().ammo_capacity;
    if f == 1.0 || most == 0 || most > 100_000 || !ok_ptr(item) { return most; }
    if !Skel::get().is_some_and(|k| rd::<usize>(inventory + 0x18) == k.entity + 0xf60) { return most; }
    let kind: unsafe extern "system" fn(usize) -> i32 = std::mem::transmute(rd::<usize>(rd::<usize>(item) + 0x380));
    let k = kind(item);
    if !(0..64).contains(&k) || NOT_AMMO.contains(&(k as u32)) { return most; }
    let now = (most as f32 * f).round() as u32;
    static TOLD: Mutex<Vec<i32>> = Mutex::new(Vec::new());
    let mut t = TOLD.lock().unwrap_or_else(|e| e.into_inner());
    if !t.contains(&k) { t.push(k); log(&format!("[ammo] kind {k}: {now} may be carried (the game's {most})")); }
    now
}

/// The price of a craft (three numbers, one for each material), worked out for the page and for paying alike. `link`:
/// what is being made; asked before the game's own function, which lets go of it.
pub unsafe fn price(link: usize, f: impl FnOnce() -> usize) -> usize {
    let entity = if ok_ptr(link) && ok_ptr(rd(link)) { let o: usize = rd(rd(link)); if ok_ptr(o) { o - 0xe0 } else { 0 } } else { 0 };
    let bullets = entity != 0 && ammo(entity).is_some_and(|k| !NOT_AMMO.contains(&k));
    let out = f();
    let x = cfg::get().ammo_cost;
    if !bullets || x == 1.0 { return out; }
    for i in 0..3 {
        let n: i32 = rd(out + i * 4);
        if (1..100_000).contains(&n) { wr(out + i * 4, (n as f32 * x).ceil() as i32); }
    }
    out
}

/// The Helsing's bolts: iron ones and explosive ones
const BOLTS: [u32; 2] = [4, 12];
/// how many times the game's own batch an item part is made in
unsafe fn batches(item: usize) -> u32 {
    let n = cfg::get().bolt_batch.round() as u32;
    if n <= 1 || !ok_ptr(item) || !ok_ptr(rd(item)) { return 1; }
    let kind: unsafe extern "system" fn(usize) -> i32 = std::mem::transmute(rd::<usize>(rd::<usize>(item) + 0x380));
    let k = kind(item);
    if k >= 0 && BOLTS.contains(&(k as u32)) { n } else { 1 }
}
/// How many pieces one go is. The game divides its price by this number and multiplies it by the pieces there is room for,
/// so a full batch costs what one bolt did, and half a batch half of it.
pub unsafe fn batch(item: usize, game: u32) -> u32 {
    let n = batches(item);
    if n == 1 { return game; }
    static TOLD: std::sync::Once = std::sync::Once::new();
    TOLD.call_once(|| log(&format!("[craft] bolts: {} at a time (the game's {game})", game * n)));
    game * n
}
/// What taking a batch apart gives: worked out by the game from its own batch of one, so ten bolts would give ten times the
/// material one batch cost. Rounded down: what is left of a batch must not pay for itself.
pub unsafe fn taken_apart(link: usize, f: impl FnOnce() -> usize) -> usize {
    let o: usize = if ok_ptr(link) && ok_ptr(rd(link)) { rd(rd(link)) } else { 0 };
    let n = if ok_ptr(o) { let e = o - 0xe0; if kind_of(e).is_some() { batches(e + 0x580) } else { 1 } } else { 1 };
    let out = f();
    if n > 1 { for i in 0..3 { let v: i32 = rd(out + i * 4); if v > 0 { wr(out + i * 4, v / n as i32); } } }
    out
}

/// what a workbench sells
const BULLETS: [u32; 9] = [0, 1, 2, 3, 4, 6, 11, 12, 18];
/// The ammunition he has on him: one entity a kind, also of kinds he has none of.
unsafe fn carried() -> Vec<(u32, u16)> {
    let Some(k) = Skel::get() else { return vec![] };
    let at: [f32; 3] = rd(k.entity + 0x130);
    let set: unsafe extern "system" fn(usize, usize, usize) = std::mem::transmute(exe(LINK_SET));
    let mut out: Vec<(u32, u16)> = vec![];
    for id in 0..0xfffeu16 {
        // a new link: the entity, its id, "look it up"
        let mut l = [0u64; 2];
        let a = l.as_mut_ptr() as usize;
        wr(a + 8, id);
        wr(a + 10, 1u8);
        let look: unsafe extern "system" fn(usize) -> usize = std::mem::transmute(exe(LINK_LOOK));
        look(a);
        let r: usize = rd(a);
        if r == 0 { continue; }
        let o: usize = if ok_ptr(r) { rd(r) } else { 0 };
        if ok_ptr(o) {
            let e = o - 0xe0;
            let p: [f32; 3] = rd(e + 0x130);
            let d = (0..3).map(|i| (p[i] - at[i]).abs()).fold(0.0, f32::max);
            if d < 1.5 {
                if let Some(k) = kind_of(e) {
                    if BULLETS.contains(&k) && !out.iter().any(|x| x.0 == k) { out.push((k, id)); }
                }
            }
        }
        set(a, r, 0); // let go of it
    }
    out
}
/// `ammo` for an entity of any sort: only the classes ammunition comes in are asked
unsafe fn kind_of(e: usize) -> Option<u32> {
    let v: usize = rd(e);
    [0x11163d0, 0x1117f60, 0x10dafa0].iter().any(|c| v == exe(*c)).then(|| ammo(e)).flatten()
}

/// Before a row lists its ammunition. `row`: +0x248 type ids (bytes), +0x252 how many, +0x258 0 = only these, 1 = all but these.
pub unsafe fn before_fill(row: usize, window: usize) {
    if cfg::get().craft_ammo <= 0.0 || !ok_ptr(row) || !ok_ptr(window) { return; }
    let first = window + 8 + 0x2268;
    let second = window + 8 + 0x24d8;
    if row != first { return; }
    // the rows the page shows: is the workbench's among them?
    let page = window + 8 + 0xc58;
    let (v, n) = (rd::<usize>(page + 0x208), rd::<u16>(page + 0x212) as usize);
    let rows: Vec<usize> = if ok_ptr(v) && n < 16 { (0..n).map(|i| rd(v + i * 8)).collect() } else { vec![] };
    let mut ours = OURS.lock().unwrap_or_else(|e| e.into_inner());
    if rows.contains(&second) {
        // at a workbench the second row has the bullets: the first one as it was
        if ours.0 == row {
            wr(row + 0x258, 0u32);
            wr(row + 0x252, ours.1);
            *ours = (0, 0);
        }
        return;
    }
    if rd::<u32>(row + 0x258) != 0 && ours.0 != row { return; }
    let source: usize = rd(window + 0x1d8);
    if !ok_ptr(source) { return; }
    let mine = source - 0x60;
    let Some((to, mut count)) = entries(mine) else {
        log("[craft] the backpack's stock is not what was expected: left alone");
        return;
    };
    let items: Vec<Option<usize>> = (0..count).map(|i| item(to + i * ENTRY)).collect();
    // entries added here earlier that a save kept but could not link again
    let mut blank: Vec<usize> = (0..count).filter(|i| items[*i].is_none()).collect();
    let blanks = blank.len();
    let mut have: Vec<u32> = items.iter().filter_map(|e| e.and_then(|e| ammo(e))).collect();
    let before = have.len();
    let shops = SHOPS.lock().unwrap_or_else(|e| e.into_inner()).clone();
    // stock to add: (kind, entity id), the workbench's first
    let mut stock: Vec<(u32, u16)> = vec![];
    for shop in shops.into_iter().rev() {
        if shop == mine || cfg::get().craft_ammo > 1.0 { continue; }
        let Some((from, n)) = entries(shop) else { continue };
        for i in 0..n {
            if let Some(k) = item(from + i * ENTRY).and_then(|e| ammo(e)) { stock.push((k, rd::<u16>(from + i * ENTRY + 0x30))); }
        }
    }
    if BULLETS.iter().any(|k| !have.contains(k) && !stock.iter().any(|s| s.0 == *k)) {
        let t = std::time::Instant::now();
        let own = carried();
        log(&format!("[craft] no workbench stock for all of them: he carries {own:?} ({:.1} ms)", t.elapsed().as_secs_f32() * 1000.0));
        stock.extend(own);
    }
    {
        for (k, id) in stock {
            if have.contains(&k) || (blank.is_empty() && count >= MAX) { continue; }
            let at = if blank.is_empty() { count } else { blank.remove(0) };
            let e = to + at * ENTRY;
            // as the game's own loader makes an entry
            let make: unsafe extern "system" fn(usize, usize, u8) = std::mem::transmute(exe(SHOP_MAKE));
            if at == count { make(e, e + ENTRY, 0); }
            wr(e + 0x40, mine);
            wr(e + 0x48, at as u32);
            wr(e + 0x58, mine);
            wr(e + 0x60, at as u32);
            wr(e + 0x30, id);
            wr(e + 0x32, 1u8);
            if at == count {
                count += 1;
                wr(to + 0x1380, count as u16);
                wr(mine + 0x1460, count as u32);
            }
            have.push(k);
        }
    }
    if ours.0 != row { *ours = (row, rd(row + 0x252)); }
    wr(row + 0x258, 1u32);
    wr(row + 0x252, 0u16);
    log(&format!("[craft] the backpack makes {} kinds of ammunition now, {before} before: {have:?}; {count} entries, {blanks} were blank", have.len()));
}

/// 6b - weapons are cleaned in the backpack as at a workbench. The weapon page puts CLEAN first on its list only when the
/// window's shop says it is a workbench (type 4); the backpack's says otherwise. That one comparison is made to always
/// agree (`cmp eax, eax`); the rest is the game's own: the cost in chemicals, the hold, the Tidyman count.
/// Asked each frame, written only when the setting changes; nothing is written over bytes that are not the expected ones.
pub fn clean_switch() {
    use std::sync::atomic::{AtomicU8, Ordering};
    // 0 = not looked yet, 1 = the game's, 2 = ours, 3 = the bytes are not what was expected: left alone
    static NOW: AtomicU8 = AtomicU8::new(0);
    const GAME: [u8; 3] = [0x83, 0xf8, 0x04];
    const OURS: [u8; 3] = [0x39, 0xc0, 0x90];
    let want: u8 = if cfg::get().backpack_clean > 0.0 { 2 } else { 1 };
    let now = NOW.load(Ordering::Relaxed);
    if now == want || now == 3 { return; }
    extern "system" { fn VirtualProtect(a: usize, n: usize, p: u32, old: *mut u32) -> i32; }
    unsafe {
        let a = exe(CLEAN_ASK);
        let has: [u8; 3] = rd(a);
        let (from, to) = if want == 2 { (GAME, OURS) } else { (OURS, GAME) };
        if has == to { NOW.store(want, Ordering::Relaxed); return; }
        if has != from {
            log(&format!("[clean] the weapon page's check is not what was expected ({has:02x?}): left alone"));
            NOW.store(3, Ordering::Relaxed);
            return;
        }
        let mut old = 0u32;
        if VirtualProtect(a, 3, 0x40, &mut old) == 0 { log("[clean] could not open the game's code"); NOW.store(3, Ordering::Relaxed); return; }
        wr(a, to);
        VirtualProtect(a, 3, old, &mut old);
        NOW.store(want, Ordering::Relaxed);
        log(if want == 2 { "[clean] weapons can be cleaned in the backpack (the Weapons tab, CLEAN)" } else { "[clean] weapons are cleaned at workbenches only, as the game has it" });
    }
}
