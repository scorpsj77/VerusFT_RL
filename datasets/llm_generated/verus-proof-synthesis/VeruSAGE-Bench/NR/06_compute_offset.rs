use vstd::prelude::*;

fn main() {}

verus! {

pub fn compute_offset(base: u64, index: u64, entry_size: u64) -> (result: u64)
    requires
        base as nat + index as nat * entry_size as nat <= u64::MAX,
    ensures
        result == base + index * entry_size,
{
    base + index * entry_size
}

} // verus!
