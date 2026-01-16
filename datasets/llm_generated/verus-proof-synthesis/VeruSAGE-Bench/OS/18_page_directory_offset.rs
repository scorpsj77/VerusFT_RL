use vstd::prelude::*;

fn main() {}

verus! {

pub const ENTRY_SIZE: usize = 8;
pub const ENTRIES_PER_TABLE: usize = 512;

pub fn entry_offset_in_bytes(idx: usize) -> (result: usize)
    requires
        idx < ENTRIES_PER_TABLE,
    ensures
        result == idx * ENTRY_SIZE,
        result < ENTRIES_PER_TABLE * ENTRY_SIZE,
{
    idx * ENTRY_SIZE
}

pub fn table_size_in_bytes() -> (result: usize)
    ensures
        result == ENTRIES_PER_TABLE * ENTRY_SIZE,
{
    ENTRIES_PER_TABLE * ENTRY_SIZE
}

pub fn offset_to_entry_index(offset: usize) -> (result: usize)
    requires
        offset % ENTRY_SIZE == 0,
        offset < ENTRIES_PER_TABLE * ENTRY_SIZE,
    ensures
        result == offset / ENTRY_SIZE,
        result < ENTRIES_PER_TABLE,
{
    offset / ENTRY_SIZE
}

} // verus!
