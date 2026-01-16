use vstd::prelude::*;

fn main() {}

verus! {

pub open spec fn aligned(addr: nat, size: nat) -> bool {
    addr % size == 0
}

pub fn is_aligned(addr: u64, alignment: u64) -> (result: bool)
    requires
        alignment > 0,
    ensures
        result <==> aligned(addr as nat, alignment as nat),
{
    addr % alignment == 0
}

} // verus!
