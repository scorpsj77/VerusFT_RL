use vstd::prelude::*;

fn main() {}

verus! {

pub fn get_low_bits(value: u64, num_bits: u32) -> (result: u64)
    requires
        num_bits <= 64,
    ensures
        num_bits == 0 ==> result == 0,
        num_bits == 64 ==> result == value,
{
    if num_bits == 0 {
        0
    } else if num_bits >= 64 {
        value
    } else {
        let mask = (1u64 << num_bits) - 1;
        value & mask
    }
}

} // verus!
