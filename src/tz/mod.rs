use crate::cpu::register::Scr;

pub mod exception;

pub fn init() {
    unsafe {
        core::arch::asm!(
            r#"
                ldr     r0, =_mon_vector_table
            "#
        );
    }
}

pub fn set_scr_ns(ns: bool) {
    Scr::modify(|reg| reg.with_ns(ns));
    aarch32_cpu::asm::isb();
}
