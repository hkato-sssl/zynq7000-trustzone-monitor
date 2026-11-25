use crate::tz::exception::MonInfo;
use aarch32_cpu::register::cpsr::ProcessorMode;

macro_rules! asm_mon_handler {
    ($handler:ident, $adjust:expr) => {
        core::arch::global_asm!(
            r#"
                .cpu cortex-a9
                .pushsection .text._asm{handler}
                .arm
                .global _asm{handler}
                .type _asm{handler}, %function
                .balign 4
            _asm{handler}:
                // Save the Non-secure context.

                sub     lr, lr, #{adjust}
                srsfd   sp, #{mon_mode}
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
                blx     {handler}

                // Return from the exception to the Non-secure world.

                add     r0, fp, #{svc_sp_offset}
                cps     #{svc_mode}
                ldmia   r0!, {{sp, lr}}
                cps     #{abt_mode}
                ldmia   r0!, {{sp, lr}}
                cps     #{und_mode}
                ldmia   r0!, {{sp, lr}}
                cps     #{irq_mode}
                ldmia   r0!, {{sp, lr}}
                cps     #{fiq_mode}
                ldmia   r0!, {{r8-r12, sp, lr}}

                cps     #{mon_mode}
                add     sp, fp, #{pc_offset}
                ldmia   fp, {{r0-r12, sp, lr}}^
                rfefd   sp!
                
                .size _asm{handler}, . - _asm{handler}
                .popsection
            "#,
            handler = sym $handler,
            adjust = const $adjust as u8,
            mon_mode = const ProcessorMode::Mon as u8,
            svc_mode = const ProcessorMode::Svc as u8,
            abt_mode = const ProcessorMode::Abt as u8,
            und_mode = const ProcessorMode::Und as u8,
            irq_mode = const ProcessorMode::Irq as u8,
            fiq_mode = const ProcessorMode::Fiq as u8,
            mon_info_size = const size_of::<MonInfo>(),
            svc_sp_offset = const core::mem::offset_of!(MonInfo, svc_sp),
            pc_offset = const core::mem::offset_of!(MonInfo, pc),
        );
    }
}

asm_mon_handler!(_smc_handler, 4);
asm_mon_handler!(_mon_prefetch_abort_handler, 4);
asm_mon_handler!(_mon_data_abort_handler, 8);
asm_mon_handler!(_mon_irq_handler, 4);
asm_mon_handler!(_mon_fiq_handler, 4);

#[unsafe(no_mangle)]
extern "C" fn _smc_handler(_ctx: *mut MonInfo) {
    loop {}
}

#[unsafe(no_mangle)]
pub extern "C" fn _mon_prefetch_abort_handler(_ctx: *mut MonInfo) {
    loop {}
}

#[unsafe(no_mangle)]
pub extern "C" fn _mon_data_abort_handler(_ctx: *mut MonInfo) {
    loop {}
}

#[unsafe(no_mangle)]
pub extern "C" fn _mon_irq_handler(_ctx: *mut MonInfo) {
    loop {}
}

#[unsafe(no_mangle)]
pub extern "C" fn _mon_fiq_handler(_ctx: *mut MonInfo) {
    loop {}
}
