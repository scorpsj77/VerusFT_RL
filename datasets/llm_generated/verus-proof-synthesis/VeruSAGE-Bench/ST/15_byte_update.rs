use vstd::prelude::*;
verus! {

pub struct MutableByteArray {
    pub data: Seq<u8>,
}

impl MutableByteArray {
    pub open spec fn len(self) -> nat {
        self.data.len()
    }

    pub open spec fn update(self, index: int, value: u8) -> Seq<u8>
        recommends
            0 <= index < self.len(),
    {
        self.data.update(index, value)
    }

    pub open spec fn is_valid_index(self, index: int) -> bool {
        0 <= index < self.len()
    }
}

pub open spec fn update_byte_spec(array: MutableByteArray, index: int, value: u8) -> MutableByteArray
    recommends
        0 <= index < array.len(),
{
    MutableByteArray { data: array.data.update(index, value) }
}

pub fn is_valid_byte_index(index: u64, len: u64) -> (result: bool)
    ensures
        result == (index < len),
{
    index < len
}

#[verifier::auto_ext_equal(assert, assert_by, ensures)]
pub proof fn lemma_update_preserves_length(array: MutableByteArray, index: int, value: u8)
    requires
        array.is_valid_index(index),
    ensures
        array.update(index, value).len() == array.len(),
{
}

#[verifier::auto_ext_equal(assert, assert_by, ensures)]
pub proof fn lemma_update_at_index(array: MutableByteArray, index: int, value: u8)
    requires
        array.is_valid_index(index),
    ensures
        array.update(index, value)[index] == value,
{
}

#[verifier::auto_ext_equal(assert, assert_by, ensures)]
pub proof fn lemma_update_preserves_other_indices(array: MutableByteArray, index: int, value: u8)
    requires
        array.is_valid_index(index),
    ensures
        forall|i: int| 0 <= i < array.len() && i != index ==> array.update(index, value)[i] == array.data[i],
{
}

pub fn main() {
}

} // verus!
