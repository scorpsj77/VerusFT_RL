use vstd::prelude::*;

fn main() {}

verus! {

pub fn div_round_up(dividend: u64, divisor: u64) -> (result: u64)
    requires
        divisor > 0,
        dividend <= u64::MAX - divisor + 1,
    ensures
        result as int == (dividend as int + divisor as int - 1) / divisor as int,
{
    (dividend + divisor - 1) / divisor
}

} // verus!
