use vstd::prelude::*;

fn main() {}

verus! {

pub const PAGE_SIZE: usize = 4096;
pub const PAGE_MASK: usize = 0xFFF;

pub fn get_page_offset(addr: usize) -> (result: usize)
    ensures
        result == addr % PAGE_SIZE,
        result < PAGE_SIZE,
{
    addr % PAGE_SIZE
}

pub fn get_page_offset_masked(addr: usize) -> (result: usize)
    ensures
        result == addr & PAGE_MASK,
        result < PAGE_SIZE,
{
    addr & PAGE_MASK
}

pub fn clear_page_offset(addr: usize) -> (result: usize)
    ensures
        result == (addr / PAGE_SIZE) * PAGE_SIZE,
        result % PAGE_SIZE == 0,
{
    (addr / PAGE_SIZE) * PAGE_SIZE
}

} // verus!
