#![no_std]
#![no_main]

#[macro_use]
extern crate user_lib;

const N: usize = 20;

#[no_mangle]
fn main() -> i32 {
    let mut a: u64 = 0;
    let mut b: u64 = 1;
    println!("[Fibonacci] First {} numbers:", N);
    for i in 0..N {
        println!("  fib({}) = {}", i, a);
        let c = a + b;
        a = b;
        b = c;
    }
    println!("Fibonacci test OK!");
    0
}