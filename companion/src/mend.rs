//! 14: a crash of the mod's own (0.9.4) with a scope on a gun, kept from happening.
//!
//! The mod notes every texture that a view draws to, in three lists: the left eye's, the right eye's and the scope's. They
//! hold bare addresses. At the start of a frame it empties the first two; the scope's is never emptied and grows for as long
//! as a scope is used (1196 entries in one crash, about 50 are right). When both eyes are drawn in one frame (a door, a
//! closed menu, a load) it goes through all three and asks each texture what it is, and some day one of them is a texture
//! that was thrown away long ago. Here the scope's list is emptied along with the other two, by the mod's own function
//! under its own lock.
use crate::{cfg, game::*};

/// After the mod has emptied the eyes' lists, at the start of a frame.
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
