//! For finding faults: the place in the game (or in here) where an access violation happens, and who called, into the log.
//! Only with log_faults = 1. The game's own handling goes on as it would.
use crate::{game, log};
use std::sync::atomic::{AtomicU32, Ordering};

#[repr(C)]
struct Record { code: u32, flags: u32, next: usize, at: usize, n: u32, _p: u32, info: [usize; 15] }
#[repr(C)]
struct Pointers { record: *const Record, context: *const u8 }

static SEEN: AtomicU32 = AtomicU32::new(0);
fn place(a: usize) -> Option<String> {
    let (g, m) = (game::exe(0), game::modv(0));
    if a > g && a < g + 0x2400000 { Some(format!("{:x}", a - g)) } else if a > m && a < m + 0xf00000 { Some(format!("mod {:x}", a - m)) } else { None }
}
unsafe extern "system" fn on_fault(p: *const Pointers) -> i32 {
    let r = &*(*p).record;
    // (0x406d1388: a thread gets its name; 0x4001000a and 0x40010006: text for a debugger)
    if matches!(r.code, 0x406d_1388 | 0x4001_000a | 0x4001_0006) { return 0; }
    let c = (*p).context;
    let reg = |o: usize| (c.add(o) as *const usize).read_unaligned();
    let sp = reg(0x98);
    // `alive` tries memory in just this way, inside Windows: those are no faults
    let at = match place(r.at) {
        Some(a) => a,
        None if r.code == 0xc000_0005 && r.at > 0x7ff0_0000_0000 => return 0,
        None => format!("{:x} (outside)", r.at),
    };
    if SEEN.fetch_add(1, Ordering::SeqCst) >= 12 { return 0; }
    let mut by = Vec::new();
    for i in 0..400 {
        if !game::alive(sp + i * 8, 8) { break; }
        if let Some(x) = place(game::rd(sp + i * 8)) { by.push(x); if by.len() == 24 { break; } }
    }
    // a call without end: who began it is at the other end of the stack
    if r.code == 0xc000_00fd {
        let base: usize;
        std::arch::asm!("mov {}, gs:[8]", out(reg) base);
        let mut far = Vec::new();
        for i in 1..6000 {
            if let Some(x) = place(game::rd(base - i * 8)) { far.push(x); if far.len() == 150 { break; } }
        }
        log(&format!("[fault] from the beginning: {}", far.join(" ")));
    }
    log(&format!("[fault] {:x} at {at}, {} {:x}; rax {:x} rcx {:x} rdx {:x} rbx {:x} rsi {:x} rdi {:x} r8 {:x} r9 {:x}; stack {}", r.code, if r.info[0] == 1 { "writes" } else { "reads" }, r.info[1], reg(0x78), reg(0x80), reg(0x88), reg(0x90), reg(0xa8), reg(0xb0), reg(0xb8), reg(0xc0), by.join(" ")));
    0
}
pub fn watch() {
    extern "system" { fn AddVectoredExceptionHandler(first: u32, f: unsafe extern "system" fn(*const Pointers) -> i32) -> usize; }
    unsafe { AddVectoredExceptionHandler(1, on_fault); }
}
