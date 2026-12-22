use crate::println;
use crate::tz::ns_context::NsRegisters;

core::arch::global_asm!(
    r#"
        .global _test_smc_start
        .global _test_smc_end
        .pushsection .text._test_smc, "ax"
        .balign 4
        .arm
        .arch_extension sec
    _test_smc_start:
        smc     #0
        smc     #2

        ldr     ip, =0f
        bx      ip

        .thumb_func
    0:
        smc     #10
        smc     #15
        b       .

        .ltorg
    _test_smc_end:
        .popsection
    "#,
);

impl_test_load_api!(_test_smc);

pub fn run(load_addr: usize) -> Result<(), &'static str> {
    load(load_addr);
    crate::cache::d_clean_and_invalidate_all();

    let mut regs = NsRegisters::new();
    regs.core.pc = load_addr as u32;
    unsafe {
        let d = crate::tz::launch_ns_world(&mut regs);
        println!("launch() -> {:?}", d);
    }
    regs.dump();

    Ok(())
}
