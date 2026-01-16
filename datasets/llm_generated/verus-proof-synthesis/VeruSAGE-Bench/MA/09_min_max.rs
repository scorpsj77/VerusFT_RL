use vstd::prelude::*;

fn main() {}

verus! {

pub fn min_u64(a: u64, b: u64) -> (result: u64)
    ensures
        result == a || result == b,
        result <= a && result <= b,
{
    if a < b { a } else { b }
}

pub fn max_u64(a: u64, b: u64) -> (result: u64)
    ensures
        result == a || result == b,
        result >= a && result >= b,
{
    if a > b { a } else { b }
}

} // verus!
