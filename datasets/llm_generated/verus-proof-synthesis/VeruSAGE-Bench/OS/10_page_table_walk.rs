use vstd::prelude::*;

fn main() {}

verus! {

pub const PAGE_TABLE_LEVELS: usize = 4;

pub fn is_valid_level(lvl: usize) -> (result: bool)
    ensures
        result <==> lvl < PAGE_TABLE_LEVELS,
{
    lvl < PAGE_TABLE_LEVELS
}

pub fn next_level(lvl: usize) -> (result: usize)
    requires
        lvl > 0,
        lvl < PAGE_TABLE_LEVELS,
    ensures
        result == lvl - 1,
        result < PAGE_TABLE_LEVELS,
{
    lvl - 1
}

pub fn is_leaf_level(lvl: usize) -> (result: bool)
    ensures
        result <==> lvl == 0,
{
    lvl == 0
}

pub fn is_top_level(lvl: usize) -> (result: bool)
    ensures
        result <==> lvl == PAGE_TABLE_LEVELS - 1,
{
    lvl == PAGE_TABLE_LEVELS - 1
}

} // verus!
