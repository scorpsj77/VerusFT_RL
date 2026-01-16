use vstd::prelude::*;

fn main() {}

verus! {

pub fn ranges_overlap(start1: u64, end1: u64, start2: u64, end2: u64) -> (result: bool)
    requires
        start1 <= end1,
        start2 <= end2,
    ensures
        result <==> (start1 < end2 && start2 < end1),
{
    start1 < end2 && start2 < end1
}

} // verus!
