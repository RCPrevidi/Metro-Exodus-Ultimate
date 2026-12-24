#![allow(clippy::missing_safety_doc)]
mod arms;
mod body;
mod bullet;
mod cfg;
mod climb;
mod craft;
mod damage;
mod dash;
mod extras;
mod fault;
mod fingers;
mod game;
mod grabs;
mod gun;
mod guns;
mod holsters;
mod input;
mod knife;
mod ladder;
mod m;
mod mend;
mod opens;
mod drops;
mod recoil;
mod lod;
mod saves;
mod sound;
mod turn;
mod vault;
mod walk;
mod wav;

use minhook::MinHook;
use openxr_sys as xr;
use std::ffi::{c_char, c_void, CStr};
use std::io::Write;
use std::sync::{Mutex, OnceLock};
use windows::Win32::Foundation::{HMODULE, MAX_PATH};
use windows::Win32::System::LibraryLoader::*;

static LOG: OnceLock<Mutex<Option<std::fs::File>>> = OnceLock::new();
pub fn log(s: &str) {
    if let Some(f) = LOG.get() {
        if let Some(f) = f.lock().unwrap_or_else(|e| e.into_inner()).as_mut() {
            let t = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|d| d.as_secs_f64()).unwrap_or(0.0);
            let _ = writeln!(f, "{:.3} {s}", t % 86400.0);
        }
    }
}
fn my_dir() -> std::path::PathBuf {
    unsafe {
        let mut h = HMODULE::default();
        let f = my_dir as fn() -> std::path::PathBuf as *const () as *const u8;
        let _ = GetModuleHandleExA(GET_MODULE_HANDLE_EX_FLAG_FROM_ADDRESS | GET_MODULE_HANDLE_EX_FLAG_UNCHANGED_REFCOUNT, windows::core::PCSTR(f), &mut h);
        let mut b = [0u16; MAX_PATH as usize];
        let n = GetModuleFileNameW(Some(h), &mut b) as usize;
        std::path::PathBuf::from(String::from_utf16_lossy(&b[..n])).parent().map(|p| p.to_path_buf()).unwrap_or_default()
    }
}

unsafe fn hook(rva: usize, to: *const (), way: &OnceLock<usize>, name: &str) {
    hook_at(game::exe(rva), rva, to, way, name)
}
unsafe fn hook_at(at: usize, rva: usize, to: *const (), way: &OnceLock<usize>, name: &str) {
    let at = at as *mut c_void;
    let r = MinHook::create_hook(at, to as *mut c_void).and_then(|o| {
        let _ = way.set(o as usize);
        MinHook::enable_hook(at)
    });
    log(&format!("[hook] {name} at {rva:x}{}", if let Err(e) = r { format!(" FAILED: {e:?}") } else { String::new() }));
}

type Fn4 = unsafe extern "system" fn(usize, usize, usize, usize) -> usize;
static ARMS: OnceLock<usize> = OnceLock::new();
unsafe extern "system" fn on_arms(a: usize, b: usize, c: usize, d: usize) -> usize {
    fingers::before_arms(a);
    body::before_arms(a);
    let f: Fn4 = std::mem::transmute(*ARMS.get().unwrap());
    f(a, b, c, d)
}

macro_rules! detour {
    ($way:ident, $name:ident, ($($a:ident: $t:ty),*) -> $r:ty, |$f:ident| $body:block) => {
        static $way: OnceLock<usize> = OnceLock::new();
        unsafe extern "system" fn $name($($a: $t),*) -> $r {
            let $f: unsafe extern "system" fn($($t),*) -> $r = std::mem::transmute(*$way.get().unwrap());
            $body
        }
    };
}
detour!(W_SPEED, on_speed, (p: usize, a: usize, b: usize, c: usize, d: u32, e: u32) -> f32, |f| { walk::speed(p, f(p, a, b, c, d, e)) });
detour!(W_PUSH, on_push, (c: usize, out: usize, wish: usize, jump: f32) -> usize, |f| {
    match walk::before_push(c, wish, jump) {
        Some((j, v)) => f(c, out, v.as_ptr() as usize, j),
        None => f(c, out, wish, jump),
    }
});
detour!(W_STEP, on_step, (c: usize, v: usize, x: f32, g: u32, dt: f32, l: i32, p1: usize, p2: usize, p3: usize) -> usize, |f| {
    walk::before_step(c);
    let r = f(c, v, x, g, dt, l, p1, p2, p3);
    walk::after_step(c);
    climb::after_step(c, dt);
    r
});
detour!(W_UPDATE, on_update, (p: usize, a: usize, b: usize, c: usize) -> usize, |f| {
    walk::before_update(p);
    craft::clean_switch();
    ladder::before_update();
    climb::before_update(p);
    extras::before_update(p);
    knife::before_update(p);
    dash::before_update(p);
    grabs::before_update(p);
    guns::before_update(p);
    recoil::before_update(p);
    lod::before_update();
    if cfg::get().log_gun > 0.0 { bullet::watch(); }
    f(p, a, b, c)
});

detour!(W_CHAR, on_character, (a: usize) -> usize, |f| {
    let r = f(a);
    climb::after_character(a);
    r
});
detour!(W_VAULT, on_vault, (c: usize) -> usize, |f| { vault::decide(c, || { f(c); }); 0 });
detour!(W_FINISH, on_finish, (ids: usize, locals: usize, mats: usize, n: u32) -> usize, |f| {
    let r = f(ids, locals, mats, n);
    fingers::after_matrices(locals, mats);
    r
});
detour!(W_SHOP, on_shop, (a: usize, b: usize, c: usize, d: usize) -> usize, |f| {
    let r = f(a, b, c, d);
    craft::made(r);
    r
});
detour!(W_AMMO, on_ammo_row, (row: usize, window: usize, c: usize, d: usize) -> usize, |f| {
    craft::before_fill(row, window);
    f(row, window, c, d)
});
detour!(W_PLACE, on_place, (h: usize, out: usize, item: usize, cur: usize) -> usize, |f| {
    let r = f(h, out, item, cur);
    gun::after_place(h, out, item);
    r
});
detour!(W_BULLET, on_bullet, (m: usize, a: usize, b: usize, c: usize, d: usize, e: usize, g: usize, h: usize, i: u32) -> usize, |f| {
    knife::shape(a, b, c);
    bullet::make(b, || f(m, a, b, c, d, e, g, h, i))
});
detour!(W_FLIGHT, on_flight, (b: usize, x: usize, y: usize, z: usize) -> usize, |f| { bullet::faster(b); f(b, x, y, z) });
detour!(W_CARRY, on_carry, (i: usize, item: usize) -> u32, |f| { craft::carry(i, item, f(i, item)) });
detour!(W_PRICE, on_price, (out: usize, a: usize, w: usize, link: usize, n: usize, b: usize, c: usize) -> usize, |f| { craft::price(link, || f(out, a, w, link, n, b, c)) });
detour!(W_BATCH, on_batch, (item: usize) -> u32, |f| { craft::batch(item, f(item)) });
detour!(W_APART, on_apart, (out: usize, a: usize, w: usize, link: usize, n: usize) -> usize, |f| { craft::taken_apart(link, || f(out, a, w, link, n)) });
detour!(W_AREA, on_area, (l: usize, out: usize, hands: usize, hand: usize, button: usize, pressed: usize) -> usize, |f| {
    holsters::find(l, hand, button, pressed, || f(l, out, hands, hand, button, pressed))
});
detour!(W_AREAS, on_areas, (l: usize, out: usize, hands: usize) -> usize, |f| {
    let r = f(l, out, hands);
    holsters::looked(l, r);
    r
});
detour!(W_FLICK, on_flick, (gun: usize, hand: usize, told: usize) -> usize, |f| { let r = f(gun, hand, told); r & !0xff | opens::flicked(gun, hand, r as u8) as usize });
detour!(W_DRUM, on_drum, (it: usize, out: usize, told: usize, d: usize) -> usize, |f| { opens::step(it, told, || f(it, out, told, d)) });
detour!(W_HANDLING, on_handling, (w: usize, s: usize, a: usize, b: usize) -> usize, |f| { drops::before(w, s); f(w, s, a, b) });
detour!(W_HIM, on_him, (p: usize, hit: usize) -> usize, |f| { damage::his(p, hit, || f(p, hit)) });
detour!(W_OTHER, on_other, (h: usize, hit: usize) -> usize, |f| { damage::others(h, hit, || f(h, hit)) });
detour!(W_OFF, on_off, (h: usize, hit: usize, n: usize) -> usize, |f| { damage::takes_off(h, hit, || f(h, hit, n)) });
detour!(W_MAKES, on_makes, (l: usize, v: usize, out: usize, on: usize, at: usize, rec: usize, a: usize, id: u16, b: usize) -> usize, |f| { guns::makes(id, out, || f(l, v, out, on, at, rec, a, id, b)) });
detour!(W_FITS, on_fits, (s: usize, parts: usize, c: usize, d: usize) -> usize, |f| { guns::fits(s, parts, |l| f(s, l, c, d)) });
detour!(W_READS, on_reads, (v: usize, class: usize, data: usize, a: usize, b: usize, c: usize, d: usize, e: usize, g: usize) -> usize, |f| {
    let r = f(v, class, data, a, b, c, d, e, g);
    guns::named(class, data);
    r
});
detour!(W_USES, on_uses, (s: usize, out: usize, hands: usize, now: usize, l: u32) -> usize, |f| { ladder::decides(hands, || f(s, out, hands, now, l)) });
detour!(W_SIGN, on_sign, (hand: u16, b: u16, c: u16, d: u16, e: u32) -> usize, |f| { f(ladder::sign(hand), b, c, d, e) });
detour!(W_VIEW, on_view, (p: usize, a: usize, b: usize, c: usize) -> usize, |f| { turn::steps(); f(p, a, b, c) });
detour!(W_LOOK, on_look, (p: usize, dt: f32, turn: usize, d: usize) -> usize, |f| { turn::frame(dt, || f(p, dt, turn, d)) });
detour!(W_EMPTY, on_empty, () -> usize, |f| { let r = f(); mend::emptied(); r });
detour!(W_NUMBER, on_number, (item: usize) -> usize, |f| { knife::carried(item, f(item)) });
detour!(W_ENDS, on_ends, (p: usize, a: usize, b: usize, c: usize) -> usize, |f| { knife::ends(p); f(p, a, b, c) });
detour!(W_BORN, on_born, (m: usize, r: usize, v: usize, d: usize) -> usize, |f| { let x = f(m, r, v, d); grabs::born(m); x });
detour!(W_SAVED, on_saved, (m: usize, a: usize, b: usize, c: usize) -> usize, |f| { grabs::saved(m); f(m, a, b, c) });
detour!(W_FISTS, on_fists, (h: usize, o: usize, a: usize, d: usize) -> usize, |f| { let x = f(h, o, a, d); knife::fists(o); x });
detour!(W_BONE, on_bone, (o: usize, s: usize, n: usize, d: usize) -> usize, |f| { let x = f(o, s, n, d); knife::bone(o); x });
detour!(W_WORN, on_worn, (at: usize, yes: usize, aside: usize, d: usize) -> usize, |f| { f(at, knife::worn(at, yes), aside, d) });
detour!(W_BELT, on_belt, (at: usize, on: usize) -> usize, |f| {
    if let (Some(s), Some(it), Some(g)) = (knife::held_state(at), knife::knife_item(), W_BELT_SOME.get()) {
        let g: unsafe extern "system" fn(usize, usize, usize) -> usize = std::mem::transmute(*g);
        return knife::draw_copy(at, || g(at, it, s.as_ptr() as usize));
    }
    f(at, knife::belt(at, on))
});
detour!(W_COPY_SHOW, on_copy_show, (id: usize, place: usize) -> usize, |f| { knife::copy_show(id, place, |p| f(id, p)) });
detour!(W_BELT_SOME, on_belt_some, (at: usize, item: usize, state: usize) -> usize, |f| {
    if knife::belt_instead(at, item) { on_belt(at, 1) } else { f(at, item, state) }
});
detour!(W_BODY, on_body, (at: usize, item: usize) -> usize, |f| { knife::draw(at, item, |i| f(at, i)) });
detour!(W_ORDER, on_order, (o: usize, n: usize) -> usize, |f| { knife::order(o, n); f(o, n) });
detour!(W_PAGE, on_page, (a: usize, b: usize, c: usize, d: usize) -> usize, |f| { saves::page(); f(a, b, c, d) });
detour!(W_DRAWN, on_drawn, (thing: usize, out: usize) -> usize, |f| {
    let was = arms::drawn(thing);
    let r = f(thing, out);
    if let Some(d) = was { game::wr(thing + 0x7d8, d); }
    r
});
detour!(W_ATTACH, on_attach, (thing: usize, t: usize, at: usize, d: usize) -> usize, |f| {
    let r = f(thing, t, at, d);
    arms::attached(thing, at);
    r
});
detour!(W_MIX, on_mix, (m: usize, a: usize, b: usize, c: usize) -> usize, |f| { sound::before_mix(m); f(m, a, b, c) });
detour!(W_SOUND, on_sound, (w: usize, n: u32, a: u32, b: u32, c: u32, name: usize, t: f32, h: usize, d: u32, e: u32) -> usize, |f| {
    let r = f(w, n, a, b, c, name, t, h, d, e);
    sound::after_play(w, n, name);
    r
});
detour!(W_KICK, on_kick, (p: usize, x: f32, y: f32) -> (), |f| { let (x, y) = recoil::scale(0, p, x, y); f(p, x, y) });
detour!(W_GUN_KICK, on_gun_kick, (p: usize, x: f32, y: f32) -> (), |f| { let (x, y) = recoil::scale(1, p, x, y); f(p, x, y) });

fn start() {
    static ONCE: OnceLock<()> = OnceLock::new();
    ONCE.get_or_init(|| {
        let dir = my_dir();
        let _ = LOG.set(Mutex::new(std::fs::File::create(dir.join("MetroExodusUltimate.log")).ok()));
        log(&format!("Metro Exodus Ultimate {}", env!("CARGO_PKG_VERSION")));
        if let Err(e) = game::check() {
            log(&format!("[build] standing down: {e}"));
            return;
        }
        cfg::init(dir);
        if cfg::get().log_faults > 0.0 { fault::watch(); }
        unsafe {
            hook(game::ARM_PRE_PASS, on_arms as *const (), &ARMS, "arms");
            hook(game::WALK_SPEED, on_speed as *const (), &W_SPEED, "walk speed");
            hook(game::CTRL_PUSH, on_push as *const (), &W_PUSH, "controller push");
            hook(game::CTRL_STEP, on_step as *const (), &W_STEP, "controller step");
            hook(game::PLAYER_UPDATE, on_update as *const (), &W_UPDATE, "player update");
            hook(game::CHARACTER, on_character as *const (), &W_CHAR, "character update");
            hook(game::VAULT_ASK, on_vault as *const (), &W_VAULT, "vault decision");
            hook(game::BONES_DONE, on_finish as *const (), &W_FINISH, "bones done");
            hook(game::SHOP_NEW, on_shop as *const (), &W_SHOP, "shop inventory");
            hook(game::AMMO_ROW, on_ammo_row as *const (), &W_AMMO, "ammunition row");
            hook(game::NUMBER, on_number as *const (), &W_NUMBER, "number carried");
            hook(game::PART_ENDS, on_ends as *const (), &W_ENDS, "a carried thing's model ends");
            hook(game::MIND_READ, on_born as *const (), &W_BORN, "creatures made");
            hook(game::MIND_SAVE, on_saved as *const (), &W_SAVED, "creatures saved");
            hook(game::HIT_HIM, on_him as *const (), &W_HIM, "hits on him");
            hook(game::HIT_OTHER, on_other as *const (), &W_OTHER, "hits on others");
            hook(game::TAKES_OFF, on_off as *const (), &W_OFF, "what a hit takes");
            hook(game::MAKES, on_makes as *const (), &W_MAKES, "things made");
            hook(game::FITS, on_fits as *const (), &W_FITS, "parts fitted");
            hook(game::READS_NAME, on_reads as *const (), &W_READS, "what they are");
            hook(game::CARRY, on_carry as *const (), &W_CARRY, "carry limit");
            hook(game::CRAFT_COST, on_price as *const (), &W_PRICE, "crafting price");
            hook(game::BATCH, on_batch as *const (), &W_BATCH, "crafting batch");
            hook(game::TAKEN_APART, on_apart as *const (), &W_APART, "taking apart");
            hook(game::BULLET_NEW, on_bullet as *const (), &W_BULLET, "bullet made");
            hook(game::BULLET_OFF, on_flight as *const (), &W_FLIGHT, "bullet off");
            hook(game::DRAWN, on_drawn as *const (), &W_DRAWN, "things in first person");
            hook(game::ATTACH, on_attach as *const (), &W_ATTACH, "attached things");
            hook(game::MIX, on_mix as *const (), &W_MIX, "mixer");
            hook(game::WEAPON_SOUND, on_sound as *const (), &W_SOUND, "weapon sounds");
            hook_at(game::modv(game::PLACE), game::PLACE, on_place as *const (), &W_PLACE, "gun placing (the mod's)");
            hook_at(game::modv(game::AREA_OF), game::AREA_OF, on_area as *const (), &W_AREA, "areas on the body (the mod's)");
            hook_at(game::modv(game::AREAS), game::AREAS, on_areas as *const (), &W_AREAS, "hands near them (the mod's)");
            hook_at(game::modv(game::USES), game::USES, on_uses as *const (), &W_USES, "what the hands use (the mod's)");
            hook_at(game::modv(game::SIGN), game::SIGN, on_sign as *const (), &W_SIGN, "its sign (the mod's)");
            hook_at(game::modv(game::FLICK), game::FLICK, on_flick as *const (), &W_FLICK, "flicks (the mod's)");
            hook_at(game::modv(game::DRUM), game::DRUM, on_drum as *const (), &W_DRUM, "drum and barrels (the mod's)");
            hook_at(game::modv(game::HANDLING), game::HANDLING, on_handling as *const (), &W_HANDLING, "the gun in hand (the mod's)");
            hook(game::VIEW, on_view as *const (), &W_VIEW, "his view");
            hook(game::LOOK, on_look as *const (), &W_LOOK, "turning");
            hook_at(game::modv(game::LISTS_EMPTY), game::LISTS_EMPTY, on_empty as *const (), &W_EMPTY, "texture lists (the mod's)");
            hook_at(game::modv(game::WORN), game::WORN, on_worn as *const (), &W_WORN, "things worn (the mod's)");
            hook_at(game::modv(game::FISTS), game::FISTS, on_fists as *const (), &W_FISTS, "fists (the mod's)");
            hook_at(game::modv(game::BONE_OF), game::BONE_OF, on_bone as *const (), &W_BONE, "the knife's bone");
            hook_at(game::modv(game::ON_BODY), game::ON_BODY, on_body as *const (), &W_BODY, "things on his body (the mod's)");
            if let Some(a) = game::build().belt_none { hook_at(game::mod_here(a), a, on_belt as *const (), &W_BELT, "throwables on the belt (the mod's)"); }
            if let Some(a) = game::build().belt_some { hook_at(game::mod_here(a), a, on_belt_some as *const (), &W_BELT_SOME, "throwables carried on the belt (the mod's)"); }
            if let Some(c) = game::build().copies { hook_at(game::mod_here(c.show), c.show, on_copy_show as *const (), &W_COPY_SHOW, "throwables' copies shown (the mod's)"); }
            hook_at(game::modv(game::DRAW_ORDER), game::DRAW_ORDER, on_order as *const (), &W_ORDER, "orders to draw them (the mod's)");
            hook(game::LOAD_PAGE, on_page as *const (), &W_PAGE, "Load page");
            hook_at(game::modv(game::KICK), game::KICK, on_kick as *const (), &W_KICK, "the kick of a shot (the mod's)");
            hook(game::GUN_KICK, on_gun_kick as *const (), &W_GUN_KICK, "the gun's own kick");
            saves::start();
        }
    });
}

struct Next {
    gipa: xr::pfn::GetInstanceProcAddr,
}
static NEXT: OnceLock<Next> = OnceLock::new();

unsafe extern "system" fn gipa(i: xr::Instance, name: *const c_char, out: *mut Option<xr::pfn::VoidFunction>) -> xr::Result {
    if CStr::from_ptr(name) == c"xrGetInstanceProcAddr" {
        *out = Some(std::mem::transmute::<*const (), xr::pfn::VoidFunction>(gipa as *const ()));
        return xr::Result::SUCCESS;
    }
    macro_rules! tap {
        ($n:ident, $way:ident, $to:path) => {{
            let r = ($n.gipa)(i, name, out);
            if let (xr::Result::SUCCESS, Some(p)) = (r, *out) {
                let _ = input::$way.set(std::mem::transmute(p));
                *out = Some(std::mem::transmute::<*const (), xr::pfn::VoidFunction>($to as *const ()));
            }
            r
        }};
    }
    match NEXT.get() {
        Some(n) => match CStr::from_ptr(name).to_bytes() {
            b"xrStringToPath" => tap!(n, STRING_TO_PATH, input::string_to_path),
            b"xrSuggestInteractionProfileBindings" => tap!(n, SUGGEST, input::suggest),
            b"xrCreateActionSpace" => tap!(n, ACTION_SPACE, input::action_space),
            b"xrApplyHapticFeedback" => tap!(n, HAPTIC, input::haptic),
            b"xrLocateViews" => tap!(n, VIEWS, input::views),
            b"xrLocateSpace" => tap!(n, LOCATE, input::locate),
            b"xrGetActionStateFloat" => tap!(n, FLOAT, input::get_float),
            b"xrGetActionStateBoolean" => tap!(n, BOOL, input::get_bool),
            b"xrGetActionStateVector2f" => tap!(n, VEC2, input::get_vec2),
            _ => (n.gipa)(i, name, out),
        },
        None => xr::Result::ERROR_HANDLE_INVALID,
    }
}
unsafe extern "system" fn create_layer_instance(info: *const xr::InstanceCreateInfo, layer: *const xr::ApiLayerCreateInfo, out: *mut xr::Instance) -> xr::Result {
    let n = (*layer).next_info;
    if n.is_null() {
        return xr::Result::ERROR_INITIALIZATION_FAILED;
    }
    let (Some(g), Some(c)) = ((*n).next_get_instance_proc_addr, (*n).next_create_api_layer_instance) else {
        return xr::Result::ERROR_INITIALIZATION_FAILED;
    };
    let mut l = *layer;
    l.next_info = (*n).next;
    let r = c(info, &l, out);
    if r.into_raw() >= 0 {
        let _ = NEXT.set(Next { gipa: g });
        start();
    }
    r
}
#[no_mangle]
pub unsafe extern "system" fn xrNegotiateLoaderApiLayerInterface(_l: *const xr::NegotiateLoaderInfo, _n: *const c_char, r: *mut xr::NegotiateApiLayerRequest) -> xr::Result {
    (*r).layer_interface_version = 1;
    (*r).layer_api_version = xr::Version::new(1, 0, 34);
    (*r).get_instance_proc_addr = Some(gipa);
    (*r).create_api_layer_instance = Some(create_layer_instance);
    xr::Result::SUCCESS
}
