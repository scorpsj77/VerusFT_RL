use vstd::prelude::*;
verus! {

pub struct PrefixSequence {
    pub data: Seq<u8>,
}

impl PrefixSequence {
    pub open spec fn len(self) -> nat {
        self.data.len()
    }

    pub open spec fn prefix(self, n: int) -> Seq<u8>
        recommends
            0 <= n <= self.len(),
    {
        self.data.subrange(0, n)
    }

    pub open spec fn has_prefix(self, prefix: Seq<u8>) -> bool {
        prefix.len() <= self.len() && self.prefix(prefix.len() as int) == prefix
    }

    pub open spec fn is_prefix_of(self, other: Seq<u8>) -> bool {
        self.len() <= other.len() && other.subrange(0, self.len() as int) == self.data
    }
}

pub open spec fn get_prefix_spec(seq: PrefixSequence, n: int) -> Seq<u8>
    recommends
        0 <= n <= seq.len(),
{
    seq.data.subrange(0, n)
}

pub fn check_prefix_length_valid(prefix_len: u64, seq_len: u64) -> (result: bool)
    ensures
        result == (prefix_len <= seq_len),
{
    prefix_len <= seq_len
}

#[verifier::auto_ext_equal(assert, assert_by, ensures)]
pub proof fn lemma_prefix_length(seq: PrefixSequence, n: int)
    requires
        0 <= n <= seq.len(),
    ensures
        seq.prefix(n).len() == n,
{
}

#[verifier::auto_ext_equal(assert, assert_by, ensures)]
pub proof fn lemma_full_sequence_is_prefix(seq: PrefixSequence)
    ensures
        seq.prefix(seq.len() as int) == seq.data,
{
}

#[verifier::auto_ext_equal(assert, assert_by, ensures)]
pub proof fn lemma_empty_prefix(seq: PrefixSequence)
    ensures
        seq.prefix(0).len() == 0,
{
}

pub fn main() {
}

} // verus!
