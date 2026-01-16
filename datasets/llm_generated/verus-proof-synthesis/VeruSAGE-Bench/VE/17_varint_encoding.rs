use vstd::prelude::*;
verus! {

pub struct VarInt {
    pub value: u64,
}

impl VarInt {
    pub open spec fn bytes_needed(value: u64) -> nat {
        if value < 128 {
            1
        } else if value < 16384 {
            2
        } else if value < 2097152 {
            3
        } else {
            4
        }
    }

    pub open spec fn encode_length(self) -> nat {
        Self::bytes_needed(self.value)
    }

    pub open spec fn small_value_one_byte(self) -> bool {
        self.value < 128 ==> self.encode_length() == 1
    }
}

pub fn check_fits_in_one_byte(value: u64) -> (result: bool)
    ensures
        result == (value < 128),
{
    value < 128
}

pub fn check_fits_in_two_bytes(value: u64) -> (result: bool)
    ensures
        result == (value < 16384),
{
    value < 16384
}

#[verifier::auto_ext_equal(assert, assert_by, ensures)]
pub proof fn lemma_small_value_encoded_short(varint: VarInt)
    requires
        varint.value < 128,
    ensures
        varint.encode_length() == 1,
{
}

pub fn main() {
}

} // verus!
