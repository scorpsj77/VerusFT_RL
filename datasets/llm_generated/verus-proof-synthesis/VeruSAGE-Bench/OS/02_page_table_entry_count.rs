use vstd::prelude::*;

fn main() {}

verus! {

pub const ENTRIES_PER_TABLE: usize = 512;

pub fn get_entries_per_table() -> (result: usize)
    ensures
        result == 512,
{
    ENTRIES_PER_TABLE
}

pub fn is_valid_entry_index(idx: usize) -> (result: bool)
    ensures
        result <==> idx < ENTRIES_PER_TABLE,
{
    idx < ENTRIES_PER_TABLE
}

pub fn next_entry_index(idx: usize) -> (result: usize)
    requires
        idx < ENTRIES_PER_TABLE - 1,
    ensures
        result == idx + 1,
        result < ENTRIES_PER_TABLE,
{
    idx + 1
}

} // verus!
