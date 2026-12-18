use crate::exception::{ExcCause, ExcInfo};
use crate::println;

#[unsafe(no_mangle)]
extern "C" fn mon_exc_handler(cause: u32, exc: &mut ExcInfo) {
    let cause = ExcCause::from(cause);
    println!("Exception Cause: {:?}", cause);
    exc.dump();
    panic!();
}
