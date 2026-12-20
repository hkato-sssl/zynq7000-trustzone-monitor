use crate::tz::ns_context::NsCoreRegisters;
use aarch32_cpu::register::cpsr::ProcessorMode;

core::arch::global_asm!(
    r#"
        .pushsection .text._asm_launch_ns_world, "ax"
        .arm
        .global _asm_launch_ns_world
        .type _asm_launch_ns_world, %function
    _asm_launch_ns_world:
        push    {{r0, r4-r11, lr}}

        // Clear SCR.NS bit.
        mrc     p15, 0, ip, c1, c1, 0   // Read SCR
        bic     ip, ip, #1
        mcr     p15, 0, ip, c1, c1, 0   // Write SCR

        cpsid   aif, #{fiq_mode}
        ldmia   r1!, {{r8-r12, sp, lr}}
        ldr     r2, [r1], #4
        msr     spsr_cxsf, r2
        cps     #{irq_mode}
        ldmia   r1!, {{sp, lr}}
        ldr     r2, [r1], #4
        msr     spsr_cxsf, r2
        cps     #{svc_mode}
        ldmia   r1!, {{sp, lr}}
        ldr     r2, [r1], #4
        msr     spsr_cxsf, r2
        cps     #{abt_mode}
        ldmia   r1!, {{sp, lr}}
        ldr     r2, [r1], #4
        msr     spsr_cxsf, r2
        cps     #{und_mode}
        ldmia   r1!, {{sp, lr}}
        ldr     r2, [r1], #4
        msr     spsr_cxsf, r2
        cps     #{mon_mode}

        // Set SCR.NS bit.
        mrc     p15, 0, ip, c1, c1, 0   // Read SCR
        orr     ip, ip, #1
        mcr     p15, 0, ip, c1, c1, 0   // Write SCR

        add     lr, r0, #{pc_offset}
        ldmia   r0, {{r0-r12, sp, lr}}^
        rfe     lr

        .size _asm_launch_ns_world, . - _asm_launch_ns_world
        .popsection
    "#,
    pc_offset = const core::mem::offset_of!(NsCoreRegisters, pc),
    fiq_mode = const ProcessorMode::Fiq as u8,
    irq_mode = const ProcessorMode::Irq as u8,
    svc_mode = const ProcessorMode::Svc as u8,
    mon_mode = const ProcessorMode::Mon as u8,
    abt_mode = const ProcessorMode::Abt as u8,
    und_mode = const ProcessorMode::Und as u8,
);

core::arch::global_asm!(
    r#"
        .pushsection .text._asm_resume_ns_world, "ax"
        .arm
        .global _asm_resume_ns_world
        .type _asm_resume_ns_world, %function
    _asm_resume_ns_world:
        cpsid   aif
        push    {{r0, r4-r11, lr}}

        add     lr, r0, #{pc_offset}
        ldmia   r0, {{r0-r12, sp, lr}}^
        rfe     lr

        .size _asm_resume_ns_world, . - _asm_resume_ns_world
        .popsection
    "#,
    pc_offset = const core::mem::offset_of!(NsCoreRegisters, pc),
);
