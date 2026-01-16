use vstd::prelude::*;

fn main() {}

verus! {

pub open spec fn spec_count(n: nat) -> nat {
    n
}

pub fn count_up_to(n: u32) -> (result: u32)
    ensures
        result == n,
{
    let mut count = 0;
    let mut i = 0;
    while i < n
        invariant
            0 <= i <= n,
            count == i,
        decreases n - i,
    {
        count = count + 1;
        i = i + 1;
    }
    count
}

} // verus!
