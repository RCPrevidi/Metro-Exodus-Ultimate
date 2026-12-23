use crate::{cfg, game::*};

pub unsafe fn emptied() {
    if cfg::get().mend_lists <= 0.0 { return; }
    let take: unsafe extern "system" fn(usize) -> u32 = std::mem::transmute(modv(LOCK));
    let give: unsafe extern "system" fn(usize) = std::mem::transmute(modv(UNLOCK));
    let empty: unsafe extern "system" fn(usize) = std::mem::transmute(modv(LIST_EMPTY));
    let lock = modv(LISTS_LOCK);
    if take(lock) != 0 { return; }
    for part in SCOPE_LISTS { empty(modv(part)); }
    give(lock);
}
