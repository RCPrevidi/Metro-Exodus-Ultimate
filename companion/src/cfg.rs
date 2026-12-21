//! Settings: `MetroExodusUltimate.ini` next to the DLL, `key = value` lines, read again when the file changes.
//! A value that does not parse or is out of range is refused with a log line and the last good one stays.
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
    // 1 elbows: where the shoulders sit under the eyes (real metres)
    body = 1.0, 0.0, 1.0;
    neck_down = 0.10, 0.0, 0.3;
    neck_back = 0.09, 0.0, 0.3;
    shoulder_down = 0.15, 0.0, 0.4;
    shoulder_forward = 0.01, -0.2, 0.3;
    vest_down = 0.10, 0.0, 0.4;
    vest_forward = -0.04, -0.2, 0.3;
    body_blend_seconds = 0.25, 0.0, 2.0;
    arm_stretch = 2.0, 0.0, 2.0;
    // the upper arm's length, times the model's own (shorter = the elbow sits higher, nearer a shorter real arm's)
    upper_arm = 1.0, 0.6, 1.3;
    // 2 climbing: how near a surface the palm must be (m), how fast he is pulled (m/s), the ledges the jump climbs over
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
    // getting over an edge: the body alone (0 = the game's own vault, with its hands)
    vault = 1.0, 0.0, 1.0;
    vault_pull = 0.0, 0.0, 1.0;
    vault_speed = 2.6, 0.5, 8.0;
    vault_depth = 0.6, 0.0, 1.5;
    // 3 the gun keeps its place when the main hand lets go of a two-handed hold
    gunstock = 1.0, 0.0, 1.0;
    stock_return_seconds = 0.15, 0.0, 1.0;
    // 4 speed
    speed = 1.3, 0.5, 3.0;
    auto_sprint_seconds = 2.0, 0.0, 30.0;
    auto_sprint_full = 5.0, 0.0, 30.0;
    auto_sprint_cone = 35.0, 5.0, 80.0;
    auto_sprint_turn = 15.0, 1.0, 90.0;
    aim_cone = 40.0, 0.0, 180.0;
    // 5 jump (its numbers are RDRVR's; height 0 = the game's own jump)
    jump_height = 1.2, 0.0, 4.0;
    jump_gravity = 29.0, 9.8, 60.0;
    sprint_jump = 1.0, 1.0, 4.0;
    // 6 all ammunition in the backpack's crafting
    craft_ammo = 1.0, 0.0, 2.0;
    ammo_cost = 0.5, 0.0, 10.0;
    ammo_capacity = 2.0, 1.0, 20.0;
    // 6b weapons cleaned in the backpack too, as at a workbench (its CLEAN, its cost in chemicals)
    backpack_clean = 1.0, 0.0, 1.0;
    // 17 bolts for the Helsing made by so many at a time, for the price of one (1 = the game's own)
    bolt_batch = 10.0, 1.0, 50.0;
    // 7 loot: times the game's own
    loot = 3.0, 0.0, 10.0;
    // 8 the medpen by the left palm (how far from straight up it may be, degrees), the buzz near a holster
    medpen_palm = 50.0, 0.0, 85.0;
    holster_buzz = 1.0, 0.0, 2.0;
    holster_away = 0.45, 0.0, 1.5;
    // 12 revolvers and the Ashot: the right stick's click opens and empties them, a flick this fast (degrees a second) shuts
    click_opens = 1.0, 0.0, 1.0;
    close_flick = 340.0, 60.0, 2000.0;
    // 13 hybrid turning: the mod's snap turn swung instead of jumped (degrees a second, easing over the last degrees)
    hybrid_turn = 1.0, 0.0, 1.0;
    hybrid_turn_speed = 360.0, 60.0, 1440.0;
    hybrid_turn_ease = 15.0, 1.0, 45.0;
    // 14 the mod's crash after a gun with a scope was used: its list of the scope's textures is never emptied
    mend_lists = 1.0, 0.0, 1.0;
    // 15 the knife: how near a hand must be to its blade to take it (m, a cylinder round the knife), how long a turn takes (s); the least speed of a cut and of the
    // fist (m/s), how soon the same one can be hit again (s); damage of each (1 = a mutant's whole health), push of the fist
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
    // 18 damage, times the game's own: what he does, what creatures and people do to him, all the rest (falls, fire, gas)
    damage_dealt = 1.0, 0.0, 100.0;
    damage_enemies = 1.0, 0.0, 100.0;
    damage_world = 0.5, 0.0, 100.0;
    // 19 the knife's dash: how far for a swing and for a thrust (m, 0 = none), how fast (m/s), seconds between two, how long
    // nothing hurts him after it (s); how fast the point must be for a swing, the hand for a thrust (m/s); its sound
    knife_dash = 1.0, 0.0, 5.0;
    knife_dash_thrust = 2.0, 0.0, 5.0;
    knife_dash_speed = 8.0, 1.0, 30.0;
    knife_dash_wait = 1.0, 0.0, 30.0;
    knife_dash_safe = 0.5, 0.0, 10.0;
    knife_swing_at = 3.0, 0.5, 20.0;
    knife_thrust_at = 1.5, 0.3, 10.0;
    knife_sound = 1.0, 0.0, 4.0;
    // the draw sound's loudness on top of knife_sound
    knife_draw_sound = 0.3, 0.0, 4.0;
    // 20 ladders by hand: the grip alone climbs them, the game's own way is on X
    ladders = 1.0, 0.0, 1.0;
    // 21 the Stallion and Sammy at the Aurora's workbench
    extra_guns = 0.0, 0.0, 1.0;
    // 16 a creature may take hold of him only so many seconds after it came this near (m); 0 = at once, as in the game
    grab_wait = 4.0, 0.0, 60.0;
    grab_near = 3.0, 1.0, 40.0;
    // 11 quick saves
    quick_saves = 1.0, 0.0, 1.0;
    quick_saves_skip = 0.0, 0.0, 1000.0;
    // 9 gunshots: times the game's own volume, the gun in his hands and everybody else's
    gun_volume = 2.2, 0.0, 8.0;
    gun_volume_others = 1.5, 0.0, 8.0;
    // 10 bullets: times the game's own speed
    bullet_speed = 3.0, 0.2, 10.0;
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
/// the folder that the settings and this DLL are in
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
