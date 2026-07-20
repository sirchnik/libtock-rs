#![no_main]
#![no_std]
use core::fmt::Write;
use libtock::console::Console;
use libtock::runtime::{set_main, stack_size};

set_main! {main}
stack_size! {0x100}

fn main() {
    let ptr = 0x1010_0700 as *const u8;
    let value: u8 = unsafe { core::ptr::read_volatile(ptr) };
    writeln!(Console::writer(), "read inside mpu 0x1010_0700: {value}").unwrap();

    for _ in 0..10000{
        core::hint::spin_loop();
    }
    writeln!(Console::writer(), "trying 0x1010_101F next").unwrap();

    let ptr = 0x1010_101F as *const u8;
    let value: u8 = unsafe { core::ptr::read_volatile(ptr) };
    writeln!(Console::writer(), "read 31 bytes over mpu 0x1010_101F: {value}").unwrap();

    for _ in 0..10000{
        core::hint::spin_loop();
    }
    writeln!(Console::writer(), "trying 0x1011_0000 next").unwrap();

    let ptr = 0x1011_0000 as *const u8;
    let value: u8 = unsafe { core::ptr::read_volatile(ptr) };
    writeln!(Console::writer(), "read somewhere bytes over mpu 0x1011_0000: {value}").unwrap();
}