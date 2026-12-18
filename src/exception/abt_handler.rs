use crate::exception::{ExcCause, ExcInfo};
use aarch32_cpu::register::cpsr::ProcessorMode;

macro_rules! asm_abort_handler {
    ($entry_name:ident, $adjust:expr, $cause:expr) => {
        core::arch::global_asm!(
            concat!(".pushsection .text.", stringify!($entry_name)),
            ".arm",
            concat!(".global ", stringify!($entry_name)),
            concat!(".type ", stringify!($entry_name), ", %function"),
            ".balign 4",
            concat!(stringify!($entry_name), ":"),
            r#"
                // Save the previous context.

                cpsid   af
                sub     lr, lr, #{adjust}
                srsfd   sp, #{mon_mode}
                cps     #{mon_mode}
                sub     sp, sp, #{exc_info_size}
                stmia   sp, {{r0-r12, sp, lr}}^
                mov     fp, sp
                bic     sp, fp, #7      // align SP to 8-byte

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
            "#,
            concat!(".size ", stringify!(entry_name), ", . - ", stringify!(entry_name)),
            ".popsection",
            adjust = const $adjust as u8,
            cause = const $cause as u8,
            exc_info_size = const size_of::<ExcInfo>(),
            fiq_regs_offset = const core::mem::offset_of!(ExcInfo, fiq_regs),
            mon_lr_offset = const core::mem::offset_of!(ExcInfo, mon_lr),
            pc_offset = const core::mem::offset_of!(ExcInfo, pc),
            fiq_mode = const ProcessorMode::Fiq as u8,
            irq_mode = const ProcessorMode::Irq as u8,
            svc_mode = const ProcessorMode::Svc as u8,
            mon_mode = const ProcessorMode::Mon as u8,
            abt_mode = const ProcessorMode::Abt as u8,
            und_mode = const ProcessorMode::Und as u8,
        );
    }
}

asm_abort_handler!(_asm_prefetch_abort_handler, 4, ExcCause::PrefetchAbort);
asm_abort_handler!(_asm_data_abort_handler, 8, ExcCause::DataAbort);
