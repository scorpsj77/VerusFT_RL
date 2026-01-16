use vstd::prelude::*;

fn main() {}

verus! {

pub const PAGE_SIZE: u64 = 4096;

pub fn pages_needed(size: u64) -> (result: u64)
    ensures
        result * PAGE_SIZE >= size,
{
    if size == 0 {
        0
    } else {
        (size + PAGE_SIZE - 1) / PAGE_SIZE
    }
}

pub fn bytes_to_pages_rounded_down(size: u64) -> (result: u64)
    ensures
        result == size / PAGE_SIZE,
{
    size / PAGE_SIZE
}

pub fn pages_to_bytes(pages: u64) -> (result: u64)
    requires
        pages <= u64::MAX / PAGE_SIZE,
    ensures
        result == pages * PAGE_SIZE,
{
    pages * PAGE_SIZE
}

} // verus!
