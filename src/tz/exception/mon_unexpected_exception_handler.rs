use crate::tz::exception::MonInfo;
use aarch32_cpu::register::cpsr::ProcessorMode;

core::arch::global_asm!(
    r#"
        .cpu cortex-a9
        .pushsection .text._asm_mon_unexpected_exception_handler
        .arm
        .global _asm_mon_unexpected_exception_handler
        .type _asm_mon_unexpected_exception_handler, %function
        .balign 4
    _asm_mon_unexpected_exception_handler:
        // Save the Non-secure context.

        srsfd   sp, #{mon_mode}
        cpsid   ifa, #{mon_mode}
        sub     sp, sp, #{mon_info_size}
        stmia   sp, {{r0-r12, sp, lr}}^
        mov     fp, sp
        bic     sp, fp, #7      // Ensure 8-byte stack alignment.

        // Save the context of ABT, UND, FIQ, IRQ, and SVC modes.

        add     r0, fp, #{svc_sp_offset}
        cps     #{svc_mode}
        stmia   r0!, {{sp, lr}}
        cps     #{abt_mode}
        stmia   r0!, {{sp, lr}}
        cps     #{und_mode}
        stmia   r0!, {{sp, lr}}
        cps     #{irq_mode}
        stmia   r0!, {{sp, lr}}
        cps     #{fiq_mode}
        stmia   r0!, {{r8-r12, sp, lr}}

        // Call the exception handler implemented in Rust.

        cps     #{mon_mode}
        mov     r0, fp
        blx     _mon_unexpected_exception_handler
        b       .

        .size _asm_mon_unexpected_exception_handler, . - _asm_mon_unexpected_exception_handler
        .popsection
    "#,
    mon_mode = const ProcessorMode::Mon as u8,
    svc_mode = const ProcessorMode::Svc as u8,
    abt_mode = const ProcessorMode::Abt as u8,
    und_mode = const ProcessorMode::Und as u8,
    irq_mode = const ProcessorMode::Irq as u8,
    fiq_mode = const ProcessorMode::Fiq as u8,
    mon_info_size = const size_of::<MonInfo>(),
    svc_sp_offset = const core::mem::offset_of!(MonInfo, svc_sp),
);

#[unsafe(no_mangle)]
pub extern "C" fn _mon_unexpected_exception_handler(_ctx: *mut MonInfo) {
    panic!("Unexpected exception vector table entry");
}
