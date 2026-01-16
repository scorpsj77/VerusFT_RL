use vstd::prelude::*;

fn main() {}

verus! {

pub fn add_ten(x: u32) -> (result: u64)
    ensures
        result == x + 10,
{
    (x as u64) + 10
}

} // verus!
