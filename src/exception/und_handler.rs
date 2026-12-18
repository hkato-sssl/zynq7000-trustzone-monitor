use crate::exception::{ExcCause, ExcInfo};
use aarch32_cpu::register::cpsr::ProcessorMode;

core::arch::global_asm!(
    r#"
        .cpu cortex-a9
        .pushsection .text._asm_undefined_handler
        .arm
        .global _asm_undefined_handler
        .type _asm_undefined_handler, %function
        .balign 4
    _asm_undefined_handler:
        // Save the previous context.

        cpsid   af, #{mon_mode}
        sub     sp, sp, #{exc_info_size}
        stmia   sp, {{r0-r12, sp, lr}}^
        mov     fp, sp
        bic     sp, fp, #7      // align SP to 8-byte

        cps     #{und_mode}
        mrs     r0, spsr
        tst     r0, #(1 << 5)   // Test SPSR.T
        subne   lr, lr, #2
        subeq   lr, lr, #4
        str     lr, [fp, #{pc_offset}]
        str     r0, [fp, #{spsr_offset}]

        // save the other mode's context.

        add     r0, fp, #{fiq_regs_offset}
        cps     #{fiq_mode}
        stmia   r0!, {{r8-r12}}
        mrs     r1, spsr
        stmia   r0!, {{sp, lr}}
        str     r1, [r0], #4
        cps     #{irq_mode}
        mrs     r1, spsr
        stmia   r0!, {{sp, lr}}
        str     r1, [r0], #4
        cps     #{svc_mode}
        mrs     r1, spsr
        stmia   r0!, {{sp, lr}}
        str     r1, [r0], #4
        cps     #{mon_mode}
        mrs     r1, spsr
        add     r2, fp, #{exc_info_size}
        stmia   r0!, {{r2, lr}}
        str     r1, [r0], #4
        cps     #{abt_mode}
        mrs     r1, spsr
        stmia   r0!, {{sp, lr}}
        str     r1, [r0], #4
        cps     #{und_mode}
        mrs     r1, spsr
        stmia   r0!, {{sp, lr}}
        str     r1, [r0], #4

        cps     #{mon_mode}
        mov     r0, #{cause}
        mov     r1, fp
        bl      mon_exc_handler

        // Return from exception handler.
        // Note: Restore only lr_mon and User mode registers.

        ldr     lr, [fp, #{mon_lr_offset}]
        add     sp, fp, #{pc_offset}
        ldmia   fp, {{r0-r12, sp, lr}}^
        rfefd   sp!

        .size _asm_und_handler, . - _asm_und_handler
        .popsection
    "#,
    cause = const ExcCause::UndefinedInstruction as u8,
    exc_info_size = const size_of::<ExcInfo>(),
    fiq_regs_offset = const core::mem::offset_of!(ExcInfo, fiq_regs),
    mon_lr_offset = const core::mem::offset_of!(ExcInfo, mon_lr),
    pc_offset = const core::mem::offset_of!(ExcInfo, pc),
    spsr_offset = const core::mem::offset_of!(ExcInfo, spsr),
    fiq_mode = const ProcessorMode::Fiq as u8,
    irq_mode = const ProcessorMode::Irq as u8,
    svc_mode = const ProcessorMode::Svc as u8,
    mon_mode = const ProcessorMode::Mon as u8,
    abt_mode = const ProcessorMode::Abt as u8,
    und_mode = const ProcessorMode::Und as u8,
);
