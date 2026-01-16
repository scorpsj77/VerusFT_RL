use vstd::prelude::*;

fn main() {}

verus! {

pub const ENTRY_BITS: usize = 9;
pub const ENTRY_MASK: usize = 0x1FF;

pub fn extract_page_table_index(vaddr: u64, lvl: usize) -> (result: usize)
    requires
        lvl <= 3,
    ensures
        result < 512,
{
    let shift = 12 + (lvl * 9);
    let idx = (vaddr >> shift) & (ENTRY_MASK as u64);
    idx as usize
}

pub fn pml4_index(vaddr: u64) -> (result: usize)
    ensures
        result < 512,
{
    extract_page_table_index(vaddr, 3)
}

pub fn pdpt_index(vaddr: u64) -> (result: usize)
    ensures
        result < 512,
{
    extract_page_table_index(vaddr, 2)
}

} // verus!
