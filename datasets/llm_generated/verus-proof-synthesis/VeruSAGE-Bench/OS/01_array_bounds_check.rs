use vstd::prelude::*;

fn main() {}

verus! {

pub const ARRAY_SIZE: usize = 512;

pub fn is_valid_index(idx: usize) -> (result: bool)
    ensures
        result <==> idx < ARRAY_SIZE,
{
    idx < ARRAY_SIZE
}

pub fn get_bounds_checked_index(idx: usize, default_val: usize) -> (result: usize)
    requires
        default_val < ARRAY_SIZE,
    ensures
        result < ARRAY_SIZE,
        result == if idx < ARRAY_SIZE { idx } else { default_val },
{
    if idx < ARRAY_SIZE {
        idx
    } else {
        default_val
    }
}

} // verus!
