#![no_main]
#![no_std]

mod vga_buffer;
use core::panic::PanicInfo;

#[panic_handler]
fn panic(_info: &PanicInfo) -> ! {
    loop {}
}

#[unsafe(no_mangle)]
pub extern "C" fn _start() {
    println!("Hello, World{}", "!");
    println!("some numbers: {} {}", 9, 1.37);
    loop {}
}
