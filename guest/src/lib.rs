#![cfg_attr(feature = "guest", no_std)]
use jolt::{start_cycle_tracking, end_cycle_tracking}; //A

#[jolt::provable(memory_size = 32000000000768, max_trace_length = 10000000000)]
fn fib(n: u32) -> u128 {
    start_cycle_tracking("a and b declaration");
    let mut a: u128 = 0;
    let mut b: u128 = 1;
    end_cycle_tracking("a and b declaration");
    start_cycle_tracking("fib_loop");
    let mut sum: u128;
    for _ in 1..n {
        sum = a + b;
        a = b;
        b = sum;
    }
    end_cycle_tracking("fib_loop");
    b
}
