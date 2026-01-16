use vstd::prelude::*;
verus! {

pub struct TwoSequences {
    pub first: Seq<u8>,
    pub second: Seq<u8>,
}

impl TwoSequences {
    pub open spec fn total_length(self) -> nat {
        self.first.len() + self.second.len()
    }

    pub open spec fn concatenated(self) -> Seq<u8> {
        self.first.add(self.second)
    }

    pub open spec fn can_concatenate(self) -> bool {
        self.total_length() <= u64::MAX
    }
}

pub open spec fn concatenate_sequences_spec(seqs: TwoSequences) -> Seq<u8> {
    seqs.first.add(seqs.second)
}

#[verifier::auto_ext_equal(assert, assert_by, ensures)]
pub proof fn lemma_concatenation_length(s1: Seq<u8>, s2: Seq<u8>)
    ensures
        s1.add(s2).len() == s1.len() + s2.len(),
{
}

#[verifier::auto_ext_equal(assert, assert_by, ensures)]
pub proof fn lemma_concatenation_first_part(s1: Seq<u8>, s2: Seq<u8>)
    ensures
        forall|i: int| 0 <= i < s1.len() ==> s1.add(s2)[i] == s1[i],
{
}

#[verifier::auto_ext_equal(assert, assert_by, ensures)]
pub proof fn lemma_concatenation_second_part(s1: Seq<u8>, s2: Seq<u8>)
    ensures
        forall|i: int| 0 <= i < s2.len() ==> s1.add(s2)[s1.len() + i] == s2[i],
{
}

pub fn main() {
}

} // verus!
