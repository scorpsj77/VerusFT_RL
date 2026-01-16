use vstd::prelude::*;

fn main() {}

verus! {

pub const PAGE_SHIFT: usize = 12;
pub const LARGE_PAGE_SHIFT: usize = 21;
pub const HUGE_PAGE_SHIFT: usize = 30;

pub fn get_page_shift(lvl: usize) -> (result: usize)
    requires
        lvl <= 2,
    ensures
        result == if lvl == 0 { 12usize } else if lvl == 1 { 21usize } else { 30usize },
{
    if lvl == 0 {
        PAGE_SHIFT
    } else if lvl == 1 {
        LARGE_PAGE_SHIFT
    } else {
        HUGE_PAGE_SHIFT
    }
}

pub fn addr_to_page_number(addr: u64, lvl: usize) -> (result: u64)
    requires
        lvl <= 2,
{
    let shift = get_page_shift(lvl);
    addr >> shift
}

} // verus!
