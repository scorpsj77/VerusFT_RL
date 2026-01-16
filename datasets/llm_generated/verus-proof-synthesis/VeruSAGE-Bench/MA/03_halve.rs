use vstd::prelude::*;

fn main() {}

verus! {

pub fn halve(x: u64) -> (result: u64)
    ensures
        result == x / 2,
{
    x / 2
}

} // verus!
