use vstd::prelude::*;
verus! {

pub struct ComparableSequences {
    pub seq1: Seq<u8>,
    pub seq2: Seq<u8>,
}

impl ComparableSequences {
    pub open spec fn have_equal_length(self) -> bool {
        self.seq1.len() == self.seq2.len()
    }

    pub open spec fn are_equal(self) -> bool {
        self.seq1 == self.seq2
    }

    pub open spec fn equal_at_index(self, index: int) -> bool
        recommends
            0 <= index < self.seq1.len(),
            0 <= index < self.seq2.len(),
    {
        self.seq1[index] == self.seq2[index]
    }
}

pub open spec fn check_sequences_equal_spec(seqs: ComparableSequences) -> bool {
    seqs.are_equal()
}

pub open spec fn check_length_equal_spec(seqs: ComparableSequences) -> bool {
    seqs.have_equal_length()
}

pub fn check_length_equal_u64(len1: u64, len2: u64) -> (result: bool)
    ensures
        result == (len1 == len2),
{
    len1 == len2
}

#[verifier::auto_ext_equal(assert, assert_by, ensures)]
pub proof fn lemma_equal_sequences_have_equal_length(s1: Seq<u8>, s2: Seq<u8>)
    requires
        s1 == s2,
    ensures
        s1.len() == s2.len(),
{
}

#[verifier::auto_ext_equal(assert, assert_by, ensures)]
pub proof fn lemma_equal_sequences_equal_at_all_indices(s1: Seq<u8>, s2: Seq<u8>)
    requires
        s1 == s2,
    ensures
        forall|i: int| 0 <= i < s1.len() ==> s1[i] == s2[i],
{
}

pub fn main() {
}

} // verus!
