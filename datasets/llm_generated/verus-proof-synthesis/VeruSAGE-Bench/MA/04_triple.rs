use vstd::prelude::*;

fn main() {}

verus! {

pub fn triple(x: u32) -> (result: u64)
    ensures
        result == 3 * x,
{
    3 * (x as u64)
}

} // verus!
