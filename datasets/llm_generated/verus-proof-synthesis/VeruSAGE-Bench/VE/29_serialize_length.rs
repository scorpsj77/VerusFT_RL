use vstd::prelude::*;
verus! {

pub struct LengthPrefixedData {
    pub data: Seq<u8>,
}

impl LengthPrefixedData {
    pub open spec fn data_len(self) -> nat {
        self.data.len()
    }

    pub open spec fn serialize_with_length(self) -> Seq<u8>
        recommends
            self.data_len() <= 255,
    {
        seq![self.data_len() as u8].add(self.data)
    }

    pub open spec fn serialized_length(self) -> nat
        recommends
            self.data_len() <= 255,
    {
        1 + self.data_len()
    }

    pub open spec fn length_property(self) -> bool
        recommends
            self.data_len() <= 255,
    {
        self.serialize_with_length().len() == self.serialized_length()
    }
}

pub fn check_data_fits_in_byte(len: u64) -> (result: bool)
    ensures
        result == (len <= 255),
{
    len <= 255
}

pub fn compute_serialized_length(data_len: u64) -> (result: u64)
    requires
        data_len <= 255,
        data_len < u64::MAX,
    ensures
        result == data_len + 1,
{
    data_len + 1
}

#[verifier::auto_ext_equal(assert, assert_by, ensures)]
pub proof fn lemma_serialize_length_correct(data: LengthPrefixedData)
    requires
        data.data_len() <= 255,
    ensures
        data.length_property(),
{
}

pub fn main() {
}

} // verus!
