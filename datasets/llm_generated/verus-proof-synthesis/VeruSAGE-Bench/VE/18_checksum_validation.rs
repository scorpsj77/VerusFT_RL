use vstd::prelude::*;
verus! {

pub struct ChecksummedData {
    pub data: Seq<u8>,
    pub checksum: u8,
}

impl ChecksummedData {
    pub open spec fn compute_checksum(data: Seq<u8>) -> u8 {
        if data.len() == 0 {
            0
        } else {
            data[0]
        }
    }

    pub open spec fn is_valid(self) -> bool {
        self.checksum == Self::compute_checksum(self.data)
    }

    pub open spec fn validate_property(self) -> bool {
        self.is_valid() ==> self.checksum == Self::compute_checksum(self.data)
    }
}

pub fn compute_simple_checksum(first_byte: u8) -> (result: u8)
    ensures
        result == first_byte,
{
    first_byte
}

pub fn check_checksum_matches(actual: u8, expected: u8) -> (result: bool)
    ensures
        result == (actual == expected),
{
    actual == expected
}

#[verifier::auto_ext_equal(assert, assert_by, ensures)]
pub proof fn lemma_valid_checksum(data: ChecksummedData)
    requires
        data.is_valid(),
    ensures
        data.checksum == ChecksummedData::compute_checksum(data.data),
{
}

pub fn main() {
}

} // verus!
