use crate::exception::ExcInfo;
use crate::println;

#[unsafe(no_mangle)]
extern "C" fn mon_exc_unused_handler(exc: &ExcInfo) -> ! {
    println!("## Unused Exception Handler ##");
    exc.dump();
    loop {}
}
