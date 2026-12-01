use crate::tz::slcr;
use core::sync::atomic::{AtomicU32, Ordering};

const MAX_BACKUP_SIZE: usize = 32;
const VECTOR_ADDR: *mut u8 = 0x0000_0000 as *mut u8;
const VEC_CODE_START: *const u8 = core::ptr::addr_of!(__secondary_boot_vector);
const VEC_CODE_END: *const u8 = core::ptr::addr_of!(__secondary_boot_vector_end);
const BACKUP_BUFFER: *mut u8 = core::ptr::addr_of!(__backup_boot_vector) as *mut u8;

static WAKE_UP: AtomicU32 = AtomicU32::new(0);

#[cfg(target_arch = "arm")]
core::arch::global_asm!(
    r#"
        .pushsection .text.secondary_boot_vector
        .arm
        .type __secondary_boot_vector, %function
    __secondary_boot_vector:
        ldr     pc, 0f
    0:
        .word   _start
    __secondary_boot_vector_end:

        .size   __secondary_boot_vector, . - __secondary_boot_vector
        .popsection

        .pushsection .bss.backup_boot_vector
        .balign 32
    __backup_boot_vector:
        .space  {backup_size}
    "#,
    backup_size = const MAX_BACKUP_SIZE,
);

unsafe extern "C" {
    static __secondary_boot_vector: u8;
    static __secondary_boot_vector_end: u8;
    static __backup_boot_vector: u8;
}

pub fn start_secondary_processor() {
    aarch32_cpu::interrupt::free(|| {
        slcr::unlock(|| slcr::stop_secondary_processor());
        setup_secondary_boot_vector();
        slcr::unlock(|| slcr::start_secondary_processor());
    });

    wait_for_secondary_processor();
    restore_boot_vector();
}

fn wait_for_secondary_processor() {
    while WAKE_UP.load(Ordering::SeqCst) == 0 {
        core::hint::spin_loop();
    }
}

pub fn notify_wake_up() {
    WAKE_UP.fetch_add(1, Ordering::SeqCst);
}

fn vec_code_size() -> usize {
    let sz = unsafe { VEC_CODE_END.byte_offset_from(VEC_CODE_START) as usize };
    assert!(sz <= MAX_BACKUP_SIZE);
    sz
}

unsafe fn copy_to_vector(src: *const u8) {
    let copy_size = vec_code_size();
    for i in 0..copy_size {
        unsafe {
            let d = core::ptr::read_volatile(src.wrapping_add(i));
            core::ptr::write_volatile(VECTOR_ADDR.wrapping_add(i), d);
        }
    }
    crate::cache::d_clean_range(VECTOR_ADDR as u32, copy_size as u32);
}

unsafe fn copy_from_vector(dst: *mut u8) {
    let copy_size = vec_code_size();
    for i in 0..copy_size {
        unsafe {
            let d = core::ptr::read_volatile(VECTOR_ADDR.wrapping_add(i));
            core::ptr::write_volatile(dst.wrapping_add(i), d);
        }
    }
}

fn setup_secondary_boot_vector() {
    unsafe {
        copy_from_vector(BACKUP_BUFFER);
        copy_to_vector(VEC_CODE_START);
    }
}

fn restore_boot_vector() {
    unsafe {
        copy_to_vector(BACKUP_BUFFER);
    }
}
