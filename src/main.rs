#![no_std]
#![no_main]

use panic_halt as _;

#[attiny_hal::entry]
fn main() -> ! {
    loop {
        core::hint::spin_loop();
    }
}
