use vstd::prelude::*;

fn main() {}

verus! {

pub fn extract_bits(value: u64, shift: u64, mask: u64) -> (result: u64)
    ensures
        result == (value >> shift) & mask,
{
    (value >> shift) & mask
}

pub fn extract_bit(value: u64, bit_pos: u64) -> (result: bool)
    requires
        bit_pos < 64,
    ensures
        result <==> ((value >> bit_pos) & 1) == 1,
{
    ((value >> bit_pos) & 1) == 1
}

pub fn set_bit(value: u64, bit_pos: u64) -> (result: u64)
    requires
        bit_pos < 64,
    ensures
        result == value | (1u64 << bit_pos),
{
    value | (1u64 << bit_pos)
}

pub fn clear_bit(value: u64, bit_pos: u64) -> (result: u64)
    requires
        bit_pos < 64,
    ensures
        result == value & !(1u64 << bit_pos),
{
    value & !(1u64 << bit_pos)
}

} // verus!
