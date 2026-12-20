//! Metro Exodus Ultimate: an OpenXR API layer that adds to RippeR37's Metro Exodus VR mod (0.9.4) from outside. None of the
//! mod's or the game's files are changed; without the layer's environment variables nothing here is ever loaded.
#![allow(clippy::missing_safety_doc)]
mod arms;
mod body;
mod bullet;
mod cfg;
mod climb;
mod craft;
mod extras;
mod fingers;
mod game;
mod gun;
mod holsters;
mod input;
mod m;
mod mend;
mod opens;
mod saves;
mod sound;
mod turn;
mod vault;
mod walk;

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

/// A hook on a function, at its address. The way on to the original (the mod's own hook included) is stored before the
/// hook goes live, so no call can find it empty.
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

/// a detour with its way on, checked before use: until it is set the call goes nowhere, so `hook` runs at start-up only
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
    climb::before_update(p);
    extras::before_update(p);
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
detour!(W_BULLET, on_bullet, (m: usize, a: usize, b: usize, c: usize, d: usize, e: usize, g: usize, h: usize, i: u32) -> usize, |f| { bullet::make(|| f(m, a, b, c, d, e, g, h, i)) });
detour!(W_FLIGHT, on_flight, (b: usize, x: usize, y: usize, z: usize) -> usize, |f| { bullet::faster(b); f(b, x, y, z) });
detour!(W_CARRY, on_carry, (i: usize, item: usize) -> u32, |f| { craft::carry(i, item, f(i, item)) });
detour!(W_PRICE, on_price, (out: usize, a: usize, w: usize, link: usize, n: usize, b: usize, c: usize) -> usize, |f| { craft::price(link, || f(out, a, w, link, n, b, c)) });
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
detour!(W_VIEW, on_view, (p: usize, a: usize, b: usize, c: usize) -> usize, |f| { turn::steps(); f(p, a, b, c) });
detour!(W_LOOK, on_look, (p: usize, dt: f32, turn: usize, d: usize) -> usize, |f| { turn::frame(dt, || f(p, dt, turn, d)) });
detour!(W_EMPTY, on_empty, () -> usize, |f| { let r = f(); mend::emptied(); r });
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
            hook(game::CARRY, on_carry as *const (), &W_CARRY, "carry limit");
            hook(game::CRAFT_COST, on_price as *const (), &W_PRICE, "crafting price");
            hook(game::BULLET_NEW, on_bullet as *const (), &W_BULLET, "bullet made");
            hook(game::BULLET_OFF, on_flight as *const (), &W_FLIGHT, "bullet off");
            hook(game::DRAWN, on_drawn as *const (), &W_DRAWN, "things in first person");
            hook(game::ATTACH, on_attach as *const (), &W_ATTACH, "attached things");
            hook(game::MIX, on_mix as *const (), &W_MIX, "mixer");
            hook(game::WEAPON_SOUND, on_sound as *const (), &W_SOUND, "weapon sounds");
            hook_at(game::modv(game::PLACE), game::PLACE, on_place as *const (), &W_PLACE, "gun placing (the mod's)");
            hook_at(game::modv(game::AREA_OF), game::AREA_OF, on_area as *const (), &W_AREA, "areas on the body (the mod's)");
            hook_at(game::modv(game::AREAS), game::AREAS, on_areas as *const (), &W_AREAS, "hands near them (the mod's)");
            hook_at(game::modv(game::FLICK), game::FLICK, on_flick as *const (), &W_FLICK, "flicks (the mod's)");
            hook_at(game::modv(game::DRUM), game::DRUM, on_drum as *const (), &W_DRUM, "drum and barrels (the mod's)");
            hook(game::VIEW, on_view as *const (), &W_VIEW, "his view");
            hook(game::LOOK, on_look as *const (), &W_LOOK, "turning");
            hook_at(game::modv(game::LISTS_EMPTY), game::LISTS_EMPTY, on_empty as *const (), &W_EMPTY, "texture lists (the mod's)");
            hook(game::LOAD_PAGE, on_page as *const (), &W_PAGE, "Load page");
            saves::start();
        }
    });
}

// ------------------------------------------------------------------ the layer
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
