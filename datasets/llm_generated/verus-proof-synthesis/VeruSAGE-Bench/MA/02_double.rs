use vstd::prelude::*;

fn main() {}

verus! {

pub fn double(x: u32) -> (result: u64)
    ensures
        result == 2 * x,
{
    2 * (x as u64)
}

} // verus!
