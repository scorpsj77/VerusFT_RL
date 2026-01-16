use vstd::prelude::*;

fn main() {}

verus! {

pub open spec fn aligned(addr: nat, size: nat) -> bool {
    addr % size == 0
}

pub fn align_down(addr: u64, alignment: u64) -> (result: u64)
    requires
        alignment > 0,
    ensures
        result <= addr,
        aligned(result as nat, alignment as nat),
{
    let quotient = addr / alignment;
    quotient * alignment
}

} // verus!
