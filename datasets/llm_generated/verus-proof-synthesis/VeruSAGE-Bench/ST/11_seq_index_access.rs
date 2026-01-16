use vstd::prelude::*;
verus! {

pub struct IndexedData {
    pub data: Seq<u8>,
}

impl IndexedData {
    pub open spec fn len(self) -> nat {
        self.data.len()
    }

    pub open spec fn get(self, index: int) -> u8
        recommends
            0 <= index < self.len(),
    {
        self.data[index]
    }

    pub open spec fn is_valid_index(self, index: nat) -> bool {
        index < self.len()
    }
}

pub open spec fn get_byte_at_spec(data: IndexedData, index: int) -> u8
    recommends
        0 <= index < data.len(),
{
    data.data[index]
}

pub fn check_index_in_bounds(index: u64, len: u64) -> (result: bool)
    ensures
        result == (index < len),
{
    index < len
}

pub open spec fn get_length_spec(data: IndexedData) -> nat {
    data.len()
}

#[verifier::auto_ext_equal(assert, assert_by, ensures)]
pub proof fn lemma_index_in_bounds(data: IndexedData, index: int)
    requires
        0 <= index < data.len(),
    ensures
        data.is_valid_index(index as nat),
{
}

pub fn main() {
}

} // verus!
