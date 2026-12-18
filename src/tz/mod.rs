mod asm;
pub mod device;
pub mod exception;
pub mod init;
pub mod ns_context;
pub mod slcr;

pub use init::init;

use crate::cpu::register::Scr;
use crate::tz::exception::NsExitCause;
use crate::tz::ns_context::{NsBankedRegisters, NsCoreRegisters, NsRegisters, NsSystemRegisters};

unsafe extern "C" {
    fn _asm_launch_ns_world(core: *mut NsCoreRegisters, banked: *const NsBankedRegisters) -> u32;
    fn _asm_resume_ns_world(core: *mut NsCoreRegisters) -> u32;
}

pub unsafe fn launch_ns_world(ctx: &mut NsRegisters) -> NsExitCause {
    unsafe {
        Scr::write_ns(true);
        ctx.system.write();
    }
    crate::println!("{:08X}", ctx.core.pc);

    let core = core::ptr::from_mut(&mut ctx.core);
    let banked = core::ptr::from_ref(&ctx.banked);
    let cause = unsafe { _asm_launch_ns_world(core, banked) };

    NsExitCause::from(cause)
}

pub unsafe fn resume_ns_world(core: &mut NsCoreRegisters) -> NsExitCause {
    let core = core::ptr::from_mut(core);
    let cause = unsafe { _asm_resume_ns_world(core) };

    NsExitCause::from(cause)
}
