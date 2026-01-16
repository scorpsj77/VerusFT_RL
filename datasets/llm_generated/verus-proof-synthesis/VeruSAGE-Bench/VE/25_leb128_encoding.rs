use vstd::prelude::*;
verus! {

pub struct LEB128 {
    pub value: u64,
}

impl LEB128 {
    pub open spec fn high_bit_set(byte: u8) -> bool {
        byte >= 128
    }

    pub open spec fn low_7_bits(byte: u8) -> u8 {
        (byte % 128) as u8
    }

    pub open spec fn is_last_byte(byte: u8) -> bool {
        !Self::high_bit_set(byte)
    }

    pub open spec fn is_continuation_byte(byte: u8) -> bool {
        Self::high_bit_set(byte)
    }
}

pub open spec fn byte_has_continuation_bit(byte: u8) -> bool {
    byte >= 128
}

pub fn check_high_bit(byte: u8) -> (result: bool)
    ensures
        result == (byte >= 128),
{
    byte >= 128
}

pub fn extract_low_7_bits(byte: u8) -> (result: u8)
    ensures
        result == (byte % 128) as u8,
        result < 128,
{
    byte % 128
}

#[verifier::auto_ext_equal(assert, assert_by, ensures)]
pub proof fn lemma_last_byte_high_bit_not_set(byte: u8)
    requires
        LEB128::is_last_byte(byte),
    ensures
        !LEB128::high_bit_set(byte),
{
}

#[verifier::auto_ext_equal(assert, assert_by, ensures)]
pub proof fn lemma_low_7_bits_bounded(byte: u8)
    ensures
        LEB128::low_7_bits(byte) < 128,
{
}

pub fn main() {
}

} // verus!
