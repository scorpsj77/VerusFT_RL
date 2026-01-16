use vstd::prelude::*;

fn main() {}

verus! {

pub fn regions_overlap(start1: u64, size1: u64, start2: u64, size2: u64) -> (result: bool)
    requires
        size1 > 0,
        size2 > 0,
        start1 <= u64::MAX - size1,
        start2 <= u64::MAX - size2,
    ensures
        result <==> !(start1 + size1 <= start2 || start2 + size2 <= start1),
{
    !(start1 + size1 <= start2 || start2 + size2 <= start1)
}

pub fn regions_are_disjoint(start1: u64, size1: u64, start2: u64, size2: u64) -> (result: bool)
    requires
        size1 > 0,
        size2 > 0,
        start1 <= u64::MAX - size1,
        start2 <= u64::MAX - size2,
    ensures
        result <==> (start1 + size1 <= start2 || start2 + size2 <= start1),
{
    start1 + size1 <= start2 || start2 + size2 <= start1
}

} // verus!
