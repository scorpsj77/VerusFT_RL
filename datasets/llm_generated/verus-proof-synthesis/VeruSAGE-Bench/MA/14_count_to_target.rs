use vstd::prelude::*;

fn main() {}

verus! {

pub fn count_to_target(target: u32) -> (result: u32)
    requires
        target <= 1000,
    ensures
        result == target,
{
    let mut count = 0;
    while count < target
        invariant
            0 <= count <= target,
            target <= 1000,
        decreases target - count,
    {
        count = count + 1;
    }
    count
}

} // verus!
