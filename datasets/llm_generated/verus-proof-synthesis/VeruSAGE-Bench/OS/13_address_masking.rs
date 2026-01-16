use vstd::prelude::*;

fn main() {}

verus! {

pub const ADDR_MASK_4KB: u64 = 0xFFFF_FFFF_FFFF_F000;
pub const OFFSET_MASK_4KB: u64 = 0xFFF;

pub fn mask_address(addr: u64, mask: u64) -> (result: u64)
    ensures
        result == addr & mask,
{
    addr & mask
}

pub fn get_page_base_address(addr: u64) -> (result: u64)
    ensures
        result == addr & ADDR_MASK_4KB,
        result % 4096 == 0,
{
    addr & ADDR_MASK_4KB
}

pub fn get_offset_in_page(addr: u64) -> (result: u64)
    ensures
        result == addr & OFFSET_MASK_4KB,
        result < 4096,
{
    addr & OFFSET_MASK_4KB
}

pub fn combine_base_and_offset(base: u64, offset: u64) -> (result: u64)
    requires
        base % 4096 == 0,
        offset < 4096,
    ensures
        result == base + offset,
{
    base + offset
}

} // verus!
