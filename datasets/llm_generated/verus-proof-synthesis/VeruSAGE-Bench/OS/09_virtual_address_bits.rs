use vstd::prelude::*;

fn main() {}

verus! {

pub const CANONICAL_BITS: u64 = 48;
pub const SIGN_BIT: u64 = 47;

pub fn is_canonical_address(addr: u64) -> (result: bool)
{
    let bit47 = (addr >> SIGN_BIT) & 1;
    let upper_bits = addr >> CANONICAL_BITS;

    if bit47 == 0 {
        upper_bits == 0
    } else {
        upper_bits == 0xFFFF
    }
}

pub fn get_canonical_low_bound() -> (result: u64)
    ensures
        result == 0,
{
    0
}

pub fn get_canonical_high_bound() -> (result: u64)
    ensures
        result == 0x0000_7FFF_FFFF_FFFF,
{
    0x0000_7FFF_FFFF_FFFF
}

} // verus!
