use vstd::prelude::*;

fn main() {}

verus! {

pub const PAGE_SIZE: usize = 4096;

pub fn is_aligned(addr: u64, alignment: u64) -> (result: bool)
    requires
        alignment > 0,
    ensures
        result <==> addr % alignment == 0,
{
    addr % alignment == 0
}

pub fn is_page_aligned(addr: u64) -> (result: bool)
    ensures
        result <==> addr % (PAGE_SIZE as u64) == 0,
{
    is_aligned(addr, PAGE_SIZE as u64)
}

pub fn align_down(addr: u64, alignment: u64) -> (result: u64)
    requires
        alignment > 0,
    ensures
        result % alignment == 0,
        result <= addr,
{
    addr - (addr % alignment)
}

} // verus!
