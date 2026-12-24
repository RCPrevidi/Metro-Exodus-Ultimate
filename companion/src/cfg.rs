use std::path::PathBuf;
use std::sync::{Mutex, OnceLock};
use std::time::{Instant, SystemTime};

macro_rules! settings {
    ($($name:ident = $def:expr, $lo:expr, $hi:expr;)*) => {
        #[derive(Clone, Copy, Debug)]
        pub struct Cfg { $(pub $name: f32,)* }
        impl Cfg {
            pub const DEFAULT: Cfg = Cfg { $($name: $def,)* };
            fn set(&mut self, k: &str, v: f32) -> Result<(), String> {
                match k {
                    $(stringify!($name) => {
                        if v.is_finite() && v >= $lo && v <= $hi { self.$name = v; Ok(()) }
                        else { Err(format!("{k} = {v} is outside {}..{}", $lo, $hi)) }
                    })*
                    _ => Err(format!("unknown setting '{k}'")),
                }
            }
        }
    };
}
settings! {
    body = 1.0, 0.0, 1.0;
    neck_down = 0.10, 0.0, 0.3;
    neck_back = 0.09, 0.0, 0.3;
    shoulder_down = 0.15, 0.0, 0.4;
    shoulder_forward = 0.01, -0.2, 0.3;
    vest_down = 0.10, 0.0, 0.4;
    vest_forward = -0.04, -0.2, 0.3;
    body_blend_seconds = 0.25, 0.0, 2.0;
    arm_stretch = 2.0, 0.0, 2.0;
    upper_arm = 1.0, 0.6, 1.3;
    climb = 1.0, 0.0, 1.0;
    climb_trigger = 1.0, 0.0, 1.0;
    climb_reach = 0.20, 0.02, 0.6;
    climb_speed = 4.0, 0.5, 10.0;
    climb_over_min = 0.4, 0.0, 2.0;
    climb_over_max = 2.0, 0.5, 3.0;
    climb_min_size = 1.1, 0.0, 2.4;
    climb_pulse = 0.5, 0.0, 1.0;
    climb_clear = 0.43, 0.3, 0.6;
    climb_hands = 1.0, 0.0, 1.0;
    wall_kick_height = 1.8, 0.2, 4.0;
    vault = 1.0, 0.0, 1.0;
    vault_pull = 0.0, 0.0, 1.0;
    vault_speed = 2.6, 0.5, 8.0;
    vault_depth = 0.6, 0.0, 1.5;
    gunstock = 1.0, 0.0, 1.0;
    stock_return_seconds = 0.15, 0.0, 1.0;
    speed = 1.0, 0.5, 3.0;
    auto_sprint_seconds = 0.0, 0.0, 30.0;
    auto_sprint_full = 5.0, 0.0, 30.0;
    auto_sprint_cone = 35.0, 5.0, 80.0;
    auto_sprint_turn = 15.0, 1.0, 90.0;
    aim_cone = 40.0, 0.0, 180.0;
    jump_height = 0.0, 0.0, 4.0;
    jump_gravity = 29.0, 9.8, 60.0;
    sprint_jump = 1.0, 1.0, 4.0;
    craft_ammo = 0.0, 0.0, 2.0;
    ammo_cost = 1.0, 0.0, 10.0;
    ammo_capacity = 1.0, 1.0, 20.0;
    backpack_clean = 0.0, 0.0, 1.0;
    bolt_batch = 1.0, 1.0, 50.0;
    loot = 1.0, 0.0, 10.0;
    medpen_palm = 50.0, 0.0, 85.0;
    holster_buzz = 1.0, 0.0, 2.0;
    holster_away = 0.45, 0.0, 1.5;
    click_opens = 1.0, 0.0, 1.0;
    close_flick = 340.0, 60.0, 2000.0;
    click_drops = 1.0, 0.0, 1.0;
    click_melee = 0.0, 0.0, 1.0;
    click_throw = 0.0, 0.0, 1.0;
    auto_update = 1.0, 0.0, 1.0;
    throwables_at_hip = 1.0, 0.0, 1.0;
    hybrid_turn = 1.0, 0.0, 1.0;
    hybrid_turn_speed = 360.0, 60.0, 1440.0;
    hybrid_turn_ease = 15.0, 1.0, 45.0;
    mend_lists = 1.0, 0.0, 1.0;
    knife = 1.0, 0.0, 1.0;
    knife_reach = 0.07, 0.02, 0.3;
    knife_flesh = 0.18, 0.02, 0.4;
    knife_turn = 0.16, 0.02, 1.0;
    knife_speed = 0.8, 0.1, 10.0;
    knife_punch_speed = 2.2, 0.5, 10.0;
    knife_again = 0.35, 0.05, 5.0;
    knife_cut = 0.34, 0.0, 100.0;
    knife_stab = 1.5, 0.0, 100.0;
    knife_fist = 0.15, 0.0, 100.0;
    knife_fling = 6.0, 0.0, 100.0;
    damage_dealt = 1.0, 0.0, 100.0;
    damage_enemies = 1.0, 0.0, 100.0;
    damage_world = 0.5, 0.0, 100.0;
    knife_dash = 1.0, 0.0, 5.0;
    knife_dash_thrust = 2.0, 0.0, 5.0;
    knife_dash_speed = 8.0, 1.0, 30.0;
    knife_dash_wait = 1.0, 0.0, 30.0;
    knife_dash_safe = 0.5, 0.0, 10.0;
    knife_swing_at = 3.0, 0.5, 20.0;
    knife_thrust_at = 1.5, 0.3, 10.0;
    knife_sound = 1.0, 0.0, 4.0;
    knife_draw_sound = 0.3, 0.0, 4.0;
    ladders = 1.0, 0.0, 1.0;
    extra_guns = 0.0, 0.0, 1.0;
    grab_wait = 0.0, 0.0, 60.0;
    grab_near = 3.0, 1.0, 40.0;
    quick_saves = 1.0, 0.0, 1.0;
    quick_saves_skip = 0.0, 0.0, 1000.0;
    autosaves_kept = 25.0, 0.0, 1000.0;
    quick_saves_kept = 5.0, 0.0, 1000.0;
    gun_volume = 1.0, 0.0, 8.0;
    gun_volume_others = 1.0, 0.0, 8.0;
    recoil = 1.0, 0.0, 2.0;
    draw_distance = 1.0, 0.5, 3.0;
    bullet_speed = 1.0, 0.2, 10.0;
    bullet_speed_others = 1.0, 0.2, 10.0;
    log_climb = 0.0, 0.0, 2.0;
    log_gun = 0.0, 0.0, 1.0;
    log_knife = 0.0, 0.0, 2.0;
    log_body = 0.0, 0.0, 2.0;
    log_damage = 0.0, 0.0, 1.0;
    log_faults = 0.0, 0.0, 1.0;
}

struct Store {
    cfg: Cfg,
    path: PathBuf,
    stamp: Option<SystemTime>,
    checked: Instant,
}
static STORE: OnceLock<Mutex<Store>> = OnceLock::new();

pub fn init(dir: PathBuf) {
    let _ = STORE.set(Mutex::new(Store { cfg: Cfg::DEFAULT, path: dir.join("MetroExodusUltimate.ini"), stamp: None, checked: Instant::now() }));
    let mut s = STORE.get().unwrap().lock().unwrap();
    reload(&mut s);
}
fn reload(s: &mut Store) {
    let stamp = std::fs::metadata(&s.path).and_then(|m| m.modified()).ok();
    if stamp == s.stamp {
        return;
    }
    s.stamp = stamp;
    let Ok(text) = std::fs::read_to_string(&s.path) else { return };
    let mut c = s.cfg;
    for (n, line) in text.lines().enumerate() {
        let l = line.split(['#', ';']).next().unwrap_or("").trim();
        if l.is_empty() || l.starts_with('[') {
            continue;
        }
        let r = match l.split_once('=') {
            Some((k, v)) => match v.trim().parse::<f32>() {
                Ok(v) => c.set(k.trim(), v),
                Err(_) => Err(format!("'{}' is not a number", v.trim())),
            },
            None => Err("no '='".into()),
        };
        if let Err(e) = r {
            crate::log(&format!("[settings] line {}: {e}; kept the old value", n + 1));
        }
    }
    s.cfg = c;
    crate::log(&format!("[settings] {c:?}"));
}
pub fn dir() -> Option<PathBuf> { Some(STORE.get()?.lock().unwrap_or_else(|e| e.into_inner()).path.parent()?.to_path_buf()) }
pub fn get() -> Cfg {
    let Some(s) = STORE.get() else { return Cfg::DEFAULT };
    let mut s = s.lock().unwrap_or_else(|e| e.into_inner());
    if s.checked.elapsed().as_secs_f32() > 1.0 {
        s.checked = Instant::now();
        reload(&mut s);
    }
    s.cfg
}
