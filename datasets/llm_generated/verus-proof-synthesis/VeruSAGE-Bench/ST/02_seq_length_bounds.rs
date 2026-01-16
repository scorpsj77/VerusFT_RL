use vstd::prelude::*;
verus! {

pub struct ByteSequence {
    pub data: Seq<u8>,
}

impl ByteSequence {
    pub open spec fn len(self) -> nat {
        self.data.len()
    }

    pub open spec fn is_empty(self) -> bool {
        self.data.len() == 0
    }

    pub open spec fn is_valid_range(self, start: nat, end: nat) -> bool {
        start <= end && end <= self.len()
    }
}

pub open spec fn check_sequence_length_spec(seq: ByteSequence, expected_len: u64) -> bool {
    seq.len() == expected_len
}

pub fn check_sequence_length_u64(len1: u64, len2: u64) -> (result: bool)
    ensures
        result == (len1 == len2),
{
    len1 == len2
}

#[verifier::auto_ext_equal(assert, assert_by, ensures)]
pub proof fn lemma_sequence_length_bounds(seq: ByteSequence)
    requires
        seq.len() > 0,
    ensures
        seq.len() >= 1,
        !seq.is_empty(),
{
}

pub fn main() {
}

} // verus!
