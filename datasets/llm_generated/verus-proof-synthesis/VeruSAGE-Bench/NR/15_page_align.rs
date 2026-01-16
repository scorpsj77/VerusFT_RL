use vstd::prelude::*;

fn main() {}

verus! {

pub const PAGE_SIZE: u64 = 4096;

pub open spec fn aligned(addr: nat, size: nat) -> bool {
    addr % size == 0
}

pub fn is_page_aligned(addr: u64) -> (result: bool)
    ensures
        result <==> aligned(addr as nat, PAGE_SIZE as nat),
{
    addr % PAGE_SIZE == 0
}

} // verus!
