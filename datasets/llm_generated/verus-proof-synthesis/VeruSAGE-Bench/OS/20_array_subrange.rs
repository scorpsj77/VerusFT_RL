use vstd::prelude::*;

fn main() {}

verus! {

pub const ARRAY_SIZE: usize = 512;

pub fn is_valid_subrange(start: usize, len: usize) -> (result: bool)
    ensures
        result <==> (start < ARRAY_SIZE && len > 0 && start <= ARRAY_SIZE - len),
{
    start < ARRAY_SIZE && len > 0 && start <= ARRAY_SIZE - len
}

pub fn subrange_end(start: usize, len: usize) -> (result: usize)
    requires
        start < ARRAY_SIZE,
        len > 0,
        start <= ARRAY_SIZE - len,
    ensures
        result == start + len,
        result <= ARRAY_SIZE,
{
    start + len
}

pub fn is_index_in_subrange(idx: usize, start: usize, len: usize) -> (result: bool)
    requires
        start < ARRAY_SIZE,
        len > 0,
        start <= ARRAY_SIZE - len,
    ensures
        result <==> (start <= idx && idx < start + len),
{
    start <= idx && idx < start + len
}

} // verus!
