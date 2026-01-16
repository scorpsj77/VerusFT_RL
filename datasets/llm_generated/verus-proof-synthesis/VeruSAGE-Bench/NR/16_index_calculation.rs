use vstd::prelude::*;

fn main() {}

verus! {

pub fn calculate_index(addr: u64, base: u64, entry_size: u64) -> (index: u64)
    requires
        entry_size > 0,
        addr >= base,
    ensures
        index as nat == (addr - base) as nat / entry_size as nat,
{
    (addr - base) / entry_size
}

} // verus!
