use vstd::prelude::*;

fn main() {}

verus! {

pub fn is_in_range(addr: u64, start: u64, end: u64) -> (result: bool)
    requires
        start <= end,
    ensures
        result <==> (start <= addr && addr < end),
{
    start <= addr && addr < end
}

pub fn is_valid_memory_region(start: u64, size: u64) -> (result: bool)
    ensures
        result <==> (size > 0 && start <= u64::MAX - size),
{
    size > 0 && start <= u64::MAX - size
}

pub fn region_contains_addr(region_start: u64, region_size: u64, addr: u64) -> (result: bool)
    requires
        region_size > 0,
        region_start <= u64::MAX - region_size,
    ensures
        result <==> (region_start <= addr && addr < region_start + region_size),
{
    region_start <= addr && addr < region_start + region_size
}

} // verus!
