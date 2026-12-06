use crate::cpu::register::Mvbar;
use aarch32_cpu::register::Cpacr;

pub mod register;

unsafe extern "C" {
    static _mon_vector_table: u8;
}

pub enum CpacrAccessPermission {
    Deninde = 0b00,
    Privileged = 0b01,
    Reserved = 0b10,
    PrivilegedAndUser = 0b11,
}

fn enable_fpu() {
    let cp11 = (CpacrAccessPermission::PrivilegedAndUser as u32) << 22;
    let cp10 = (CpacrAccessPermission::PrivilegedAndUser as u32) << 20;
    let d = Cpacr(cp11 | cp10);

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

pub fn init() {
    let vec = core::ptr::addr_of!(_mon_vector_table);
    unsafe { Mvbar::write(Mvbar::new(vec as usize)); }
    aarch32_cpu::asm::isb();

    enable_fpu();
}
