use vstd::prelude::*;
verus! {

pub struct ByteSlice {
    pub data: Seq<u8>,
}

impl ByteSlice {
    pub open spec fn len(self) -> nat {
        self.data.len()
    }

    pub open spec fn equals(self, other: ByteSlice) -> bool {
        self.data == other.data
    }

    pub open spec fn at(self, index: int) -> u8
        recommends
            0 <= index < self.len(),
    {
        self.data[index]
    }
}

pub open spec fn slices_equal_spec(s1: ByteSlice, s2: ByteSlice) -> bool {
    s1.equals(s2)
}

pub fn check_slices_equal_length(len1: u64, len2: u64) -> (result: bool)
    ensures
        result == (len1 == len2),
{
    len1 == len2
}

#[verifier::auto_ext_equal(assert, assert_by, ensures)]
pub proof fn lemma_equal_slices_have_equal_length(s1: ByteSlice, s2: ByteSlice)
    requires
        s1.equals(s2),
    ensures
        s1.len() == s2.len(),
{
}

#[verifier::auto_ext_equal(assert, assert_by, ensures)]
pub proof fn lemma_equal_slices_equal_at_index(s1: ByteSlice, s2: ByteSlice, i: int)
    requires
        s1.equals(s2),
        0 <= i < s1.len(),
    ensures
        s1.at(i) == s2.at(i),
{
}

pub fn main() {
}

} // verus!
