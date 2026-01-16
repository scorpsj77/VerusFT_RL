use vstd::prelude::*;
verus! {

pub struct DeterministicEncoder {
    pub value: u16,
}

impl DeterministicEncoder {
    pub open spec fn encode_big_endian(self) -> Seq<u8> {
        seq![
            (self.value / 256) as u8,
            (self.value % 256) as u8,
        ]
    }

    pub open spec fn encode_little_endian(self) -> Seq<u8> {
        seq![
            (self.value % 256) as u8,
            (self.value / 256) as u8,
        ]
    }

    pub open spec fn encoding_length(self) -> nat {
        2
    }

    pub open spec fn deterministic_property(self) -> bool {
        self.encode_big_endian().len() == self.encoding_length() &&
        self.encode_little_endian().len() == self.encoding_length()
    }
}

pub fn extract_high_byte(value: u16) -> (result: u8)
    ensures
        result == (value / 256) as u8,
{
    (value / 256) as u8
}

pub fn extract_low_byte(value: u16) -> (result: u8)
    ensures
        result == (value % 256) as u8,
{
    (value % 256) as u8
}

#[verifier::auto_ext_equal(assert, assert_by, ensures)]
pub proof fn lemma_encoding_has_fixed_length(encoder: DeterministicEncoder)
    ensures
        encoder.deterministic_property(),
{
}

pub fn main() {
}

} // verus!
