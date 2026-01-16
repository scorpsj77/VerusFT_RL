use vstd::prelude::*;

fn main() {}

verus! {

pub const PAGE_SIZE_4KB: usize = 0x1000;
pub const PAGE_SIZE_2MB: usize = 0x200000;
pub const PAGE_SIZE_1GB: usize = 0x40000000;

pub open spec fn spec_lvl_to_size(lvl: usize) -> usize {
    if lvl == 0 {
        0x1000
    } else if lvl == 1 {
        0x200000
    } else {
        0x40000000
    }
}

pub fn lvl_to_size(lvl: usize) -> (result: usize)
    requires
        lvl <= 2,
    ensures
        result == spec_lvl_to_size(lvl),
{
    if lvl == 0 {
        PAGE_SIZE_4KB
    } else if lvl == 1 {
        PAGE_SIZE_2MB
    } else {
        PAGE_SIZE_1GB
    }
}

pub fn is_4kb_page(lvl: usize) -> (result: bool)
    ensures
        result <==> lvl == 0,
{
    lvl == 0
}

} // verus!
