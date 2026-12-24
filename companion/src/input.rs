use openxr_sys as xr;
use std::collections::HashMap;
use std::ffi::{c_char, CStr};
use std::sync::{Mutex, OnceLock};

#[derive(Default)]
pub struct In {
    paths: HashMap<u64, String>,
    binds: HashMap<u64, Vec<String>>,
    spaces: HashMap<u64, (usize, bool)>,
    pub stick: [(f32, f32); 2],
    pub trigger: [f32; 2],
    pub squeeze: [f32; 2],
    pub buttons: HashMap<String, bool>,
    pub grip: [Option<xr::Posef>; 2],
    pub aim: [Option<xr::Posef>; 2],
    pub head: Option<xr::Posef>,
    shake: [Option<(u64, u64, u64)>; 2],
}
static IN: OnceLock<Mutex<In>> = OnceLock::new();
pub fn with<R>(f: impl FnOnce(&mut In) -> R) -> R {
    f(&mut IN.get_or_init(Default::default).lock().unwrap_or_else(|e| e.into_inner()))
}
pub fn palm_up_left() -> Option<f32> {
    let q = with(|i| i.grip[0])?.orientation;
    Some(2.0 * (q.x * q.y + q.w * q.z))
}
pub fn stick_left() -> (f32, f32) { with(|i| i.stick[0]) }

macro_rules! next {
    ($name:ident, $t:ty) => { pub static $name: OnceLock<$t> = OnceLock::new(); };
}
next!(STRING_TO_PATH, xr::pfn::StringToPath);
next!(SUGGEST, xr::pfn::SuggestInteractionProfileBindings);
next!(ACTION_SPACE, xr::pfn::CreateActionSpace);
next!(LOCATE, xr::pfn::LocateSpace);
next!(HAPTIC, xr::pfn::ApplyHapticFeedback);
next!(VIEWS, xr::pfn::LocateViews);
next!(FLOAT, xr::pfn::GetActionStateFloat);
next!(BOOL, xr::pfn::GetActionStateBoolean);
next!(VEC2, xr::pfn::GetActionStateVector2f);

pub unsafe extern "system" fn string_to_path(i: xr::Instance, s: *const c_char, out: *mut xr::Path) -> xr::Result {
    let r = STRING_TO_PATH.get().unwrap()(i, s, out);
    if r == xr::Result::SUCCESS {
        let t = CStr::from_ptr(s).to_string_lossy().into_owned();
        with(|i| i.paths.insert((*out).into_raw(), t));
    }
    r
}
pub unsafe extern "system" fn suggest(i: xr::Instance, b: *const xr::InteractionProfileSuggestedBinding) -> xr::Result {
    with(|m| {
        if m.paths.get(&(*b).interaction_profile.into_raw()).is_some_and(|p| p.ends_with("oculus/touch_controller")) {
            for k in 0..(*b).count_suggested_bindings as usize {
                let s = &*(*b).suggested_bindings.add(k);
                if let Some(p) = m.paths.get(&s.binding.into_raw()).cloned() {
                    m.binds.entry(xr::Handle::into_raw(s.action)).or_default().push(p);
                }
            }
        }
    });
    SUGGEST.get().unwrap()(i, b)
}
pub unsafe extern "system" fn action_space(s: xr::Session, c: *const xr::ActionSpaceCreateInfo, out: *mut xr::Space) -> xr::Result {
    let r = ACTION_SPACE.get().unwrap()(s, c, out);
    if r == xr::Result::SUCCESS {
        with(|m| {
            let sub = m.paths.get(&(*c).subaction_path.into_raw()).cloned().unwrap_or_default();
            let b = m.binds.get(&xr::Handle::into_raw((*c).action)).and_then(|v| v.iter().find(|p| p.starts_with(&sub) && p.contains("/pose"))).cloned();
            if let Some(b) = b {
                let hand = b.contains("/right/") as usize;
                crate::log(&format!("[input] space {} = {b}", xr::Handle::into_raw(*out)));
                m.spaces.insert(xr::Handle::into_raw(*out), (hand, b.contains("/aim/")));
            }
        });
    }
    r
}
pub unsafe extern "system" fn locate(sp: xr::Space, base: xr::Space, t: xr::Time, out: *mut xr::SpaceLocation) -> xr::Result {
    let r = LOCATE.get().unwrap()(sp, base, t, out);
    if r == xr::Result::SUCCESS && (*out).location_flags.contains(xr::SpaceLocationFlags::POSITION_VALID | xr::SpaceLocationFlags::ORIENTATION_VALID) {
        with(|m| {
            if let Some((h, aim)) = m.spaces.get(&xr::Handle::into_raw(sp)).copied() {
                let p = Some((*out).pose);
                if aim { m.aim[h] = p } else { m.grip[h] = p }
            }
        });
    }
    r
}
pub unsafe extern "system" fn haptic(s: xr::Session, i: *const xr::HapticActionInfo, h: *const xr::HapticBaseHeader) -> xr::Result {
    with(|m| {
        let p = (*i).subaction_path.into_raw();
        match m.paths.get(&p).map(|x| x.as_str()) {
            Some("/user/hand/left") => m.shake[0] = Some((xr::Handle::into_raw(s), xr::Handle::into_raw((*i).action), p)),
            Some("/user/hand/right") => m.shake[1] = Some((xr::Handle::into_raw(s), xr::Handle::into_raw((*i).action), p)),
            _ => {}
        }
    });
    let hand = with(|m| m.paths.get(&(*i).subaction_path.into_raw()).map(|x| x.ends_with("right") as usize));
    if hand.is_some_and(|k| crate::climb::hold(k).is_some()) { return xr::Result::SUCCESS; }
    HAPTIC.get().unwrap()(s, i, h)
}
pub unsafe fn pulse(hand: usize, strength: f32, ms: i64) {
    let Some(f) = HAPTIC.get() else { return };
    let mut to = with(|m| m.shake[hand]);
    if to.is_none() {
        let path = if hand == 0 { "/user/hand/left" } else { "/user/hand/right" };
        to = with(|m| {
            let p = m.paths.iter().find(|(_, v)| v.as_str() == path).map(|(k, _)| *k)?;
            m.shake[1 - hand].map(|s| (s.0, s.1, p))
        });
    }
    let Some((s, a, p)) = to else { return };
    let info = xr::HapticActionInfo { ty: xr::HapticActionInfo::TYPE, next: std::ptr::null(), action: xr::Handle::from_raw(a), subaction_path: xr::Path::from_raw(p) };
    let v = xr::HapticVibration { ty: xr::HapticVibration::TYPE, next: std::ptr::null(), duration: xr::Duration::from_nanos(ms * 1_000_000), frequency: 0.0, amplitude: strength };
    f(xr::Handle::from_raw(s), &info, &v as *const _ as *const xr::HapticBaseHeader);
}
pub unsafe extern "system" fn views(s: xr::Session, i: *const xr::ViewLocateInfo, st: *mut xr::ViewState, cap: u32, n: *mut u32, v: *mut xr::View) -> xr::Result {
    let r = VIEWS.get().unwrap()(s, i, st, cap, n, v);
    if r == xr::Result::SUCCESS && cap >= 2 && !v.is_null() && (*st).view_state_flags.contains(xr::ViewStateFlags::POSITION_VALID) {
        let (a, b) = ((*v).pose, (*v.add(1)).pose);
        let mut p = a;
        p.position.x = (a.position.x + b.position.x) * 0.5;
        p.position.y = (a.position.y + b.position.y) * 0.5;
        p.position.z = (a.position.z + b.position.z) * 0.5;
        with(|m| m.head = Some(p));
    }
    r
}
unsafe fn bind(g: *const xr::ActionStateGetInfo) -> Option<String> {
    with(|m| {
        let sub = m.paths.get(&(*g).subaction_path.into_raw()).cloned().unwrap_or_default();
        m.binds.get(&xr::Handle::into_raw((*g).action)).and_then(|v| v.iter().find(|p| p.starts_with(&sub))).cloned()
    })
}
unsafe fn only_click(g: *const xr::ActionStateGetInfo, hand: &str) -> bool {
    with(|m| {
        m.binds.get(&xr::Handle::into_raw((*g).action)).is_some_and(|v| {
            v.iter().filter(|p| p.contains(hand)).all(|p| p.ends_with("/thumbstick/click") || p.ends_with("/trackpad/click"))
        })
    })
}
pub unsafe extern "system" fn get_float(s: xr::Session, g: *const xr::ActionStateGetInfo, out: *mut xr::ActionStateFloat) -> xr::Result {
    let r = FLOAT.get().unwrap()(s, g, out);
    if let Some(p) = bind(g) {
        let (h, v) = (p.contains("/right/") as usize, (*out).current_state);
        with(|m| {
            if p.contains("/trigger/") { m.trigger[h] = v }
            if p.contains("/squeeze/") { m.squeeze[h] = v }
        });
    }
    r
}
pub unsafe extern "system" fn get_bool(s: xr::Session, g: *const xr::ActionStateGetInfo, out: *mut xr::ActionStateBoolean) -> xr::Result {
    let r = BOOL.get().unwrap()(s, g, out);
    if let Some(p) = bind(g) {
        let v = (*out).current_state == xr::TRUE;
        if p.ends_with("/left/input/x/click") && crate::saves::x_button(v) && r == xr::Result::SUCCESS {
            (*out).current_state = xr::FALSE;
            (*out).changed_since_last_sync = xr::FALSE;
        }
        let click = p.ends_with("/right/input/thumbstick/click");
        let left_click = p.ends_with("/left/input/thumbstick/click");
        let was = with(|m| m.buttons.insert(p, v)).unwrap_or(false);
        if click && r == xr::Result::SUCCESS {
            if v && !was { crate::drops::click(); }
            if crate::opens::clicked(v, was, only_click(g, "/right/")) {
                (*out).current_state = xr::FALSE;
                (*out).changed_since_last_sync = xr::FALSE;
            }
        }
        if left_click && r == xr::Result::SUCCESS && crate::cfg::get().click_throw <= 0.0 && only_click(g, "/left/") {
            (*out).current_state = xr::FALSE;
            (*out).changed_since_last_sync = xr::FALSE;
        }
    }
    r
}
pub unsafe extern "system" fn get_vec2(s: xr::Session, g: *const xr::ActionStateGetInfo, out: *mut xr::ActionStateVector2f) -> xr::Result {
    let r = VEC2.get().unwrap()(s, g, out);
    if let Some(p) = bind(g) {
        if p.contains("thumbstick") {
            let v = (*out).current_state;
            with(|m| m.stick[p.contains("/right/") as usize] = (v.x, v.y));
        }
    }
    r
}
