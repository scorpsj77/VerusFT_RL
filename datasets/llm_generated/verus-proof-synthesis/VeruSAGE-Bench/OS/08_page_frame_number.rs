use vstd::prelude::*;

fn main() {}

verus! {

pub const PAGE_SIZE: u64 = 4096;
pub const PFN_SHIFT: u64 = 12;

pub fn addr_to_pfn(addr: u64) -> (result: u64)
    ensures
        result == addr / PAGE_SIZE,
{
    addr >> PFN_SHIFT
}

pub fn pfn_to_addr(pfn: u64) -> (result: u64)
    requires
        pfn <= u64::MAX / PAGE_SIZE,
    ensures
        result == pfn * PAGE_SIZE,
        result % PAGE_SIZE == 0,
{
    pfn << PFN_SHIFT
}

pub fn is_valid_pfn(pfn: u64) -> (result: bool)
    ensures
        result <==> pfn <= u64::MAX / PAGE_SIZE,
{
    pfn <= u64::MAX / PAGE_SIZE
}

} // verus!
