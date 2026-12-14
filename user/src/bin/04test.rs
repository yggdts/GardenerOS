#![no_std]
#![no_main]

#[macro_use]
extern crate user_lib;

use user_lib::yield_;

#[unsafe(no_mangle)]
fn main() -> i32 {
    for i in 0..5 {
        println!("New app running: {}", i);
        yield_();
    }

    println!("Test new app OK!");
    0
}
