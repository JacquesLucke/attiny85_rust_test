#![no_std]
#![no_main]
#![feature(asm_experimental_arch)]

use core::{
    arch::asm,
    ptr::{read_volatile, write_volatile},
};

use panic_halt as _;

fn delay() {
    unsafe {
        for _ in 0..50_000 {
            asm!("nop");
        }
    }
}

#[attiny_hal::entry]
fn main() -> ! {
    const OFFSET: u8 = 0x20;
    // Data Direction Register B: 1 = output
    const DDRB: *mut u8 = (0x17 + OFFSET) as *mut u8;
    // Port B Data Register: 1 = high
    const PORTB: *mut u8 = (0x18 + OFFSET) as *mut u8;
    const PIN_PB3: u8 = 3;
    unsafe {
        write_volatile(DDRB, 1 << PIN_PB3);
    }
    loop {
        unsafe {
            write_volatile(PORTB, read_volatile(PORTB) | (1 << PIN_PB3));
            delay();
            write_volatile(PORTB, read_volatile(PORTB) & !(1 << PIN_PB3));
            delay();
        }
    }
}
