pub mod register;

use crate::cpu::register::Mvbar;
use crate::cpu::register::Scr;
use crate::cpu::register::{AccessRight, Cpacr};
use aarch32_cpu::register::Vbar;

unsafe extern "C" {
    static _vector_table: u8;
    static _mon_vector_table: u8;
}

pub fn init() {
    let vec = Vbar(core::ptr::addr_of!(_vector_table) as u32);
    let mvec = core::ptr::addr_of!(_mon_vector_table);
    unsafe {
        Vbar::write(vec);
        Mvbar::write(Mvbar::new(mvec as usize));
    }
    aarch32_cpu::asm::isb();

    enable_fpu();
}

pub unsafe fn with_non_secure<F, R>(f: F) -> R
where
    F: FnOnce() -> R,
{
    let d = Scr::read();
    if !d.ns() {
        unsafe {
            Scr::write_ns(true);
        }
    }

    let ret: R = f();

    if !d.ns() {
        unsafe {
            Scr::write_ns(false);
        }
    }

    ret
}

fn enable_fpu() {
    let d = Cpacr::DEFAULT
        .with_cp(11, AccessRight::FullAccess)
        .with_cp(10, AccessRight::FullAccess);

    unsafe {
        Cpacr::write(d);
        aarch32_cpu::asm::isb();

        core::arch::asm!(
            r#"
                mov     r0, #(1 << 30)  // Set FPEXC.EN
                vmsr    fpexc, r0
                mov     r0, #0
                vmsr    fpscr, r0
            "#
        );
    }
}
