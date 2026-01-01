#![no_std]
#![no_main]

use core::panic::PanicInfo;

#[link(name = "c")] 
unsafe extern "C" {
    fn write(fd: i32, buf: *const u8, count: usize) -> isize;
    fn _exit(status: i32) -> !;
}

#[unsafe(no_mangle)]
pub extern "C" fn main(_argc: i32, _argv: *const *const u8) -> ! {
    console_log("Rust Safe Wrapper + Libc Linkado + UPX = Victoria.\n");
    system_exit(0);
}

fn console_log(message: &str) {
    let bytes = message.as_bytes();
    unsafe {
        write(1, bytes.as_ptr(), bytes.len());
    }
}

fn system_exit(code: i32) -> ! {
    unsafe { _exit(code) }
}

#[panic_handler]
fn panic(_info: &PanicInfo) -> ! {
    system_exit(1);
}
