//! The blink app.

#![no_main]
#![no_std]

use core::fmt::Write;

use libtock::alarm::{Alarm, Milliseconds};
use libtock::runtime::{set_main, stack_size};
use libtock::console::Console;

set_main! {main}
stack_size! {0x200}

fn main() {
    let mut console = Console::writer();
    let mut count = 0;
    loop {
        writeln!(console, "Count: {} <====", count).unwrap();

        Alarm::sleep_for(Milliseconds(250)).unwrap();

        count += 1;
    }
}
