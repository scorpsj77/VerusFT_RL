use vstd::prelude::*;
verus! {

pub struct PrefixFreeEncoding {
    pub encoded: Seq<u8>,
}

impl PrefixFreeEncoding {
    pub open spec fn len(self) -> nat {
        self.encoded.len()
    }

    pub open spec fn is_prefix_of(self, other: PrefixFreeEncoding) -> bool {
        self.len() <= other.len() &&
        other.encoded.subrange(0, self.len() as int) == self.encoded
    }

    pub open spec fn prefix_free_property(self, other: PrefixFreeEncoding) -> bool {
        (self.is_prefix_of(other) && self.len() < other.len()) ==> self.encoded != other.encoded
    }
}

pub open spec fn not_proper_prefix(enc1: PrefixFreeEncoding, enc2: PrefixFreeEncoding) -> bool {
    !(enc1.is_prefix_of(enc2) && enc1.len() < enc2.len())
}

pub fn check_length_less_equal(len1: u64, len2: u64) -> (result: bool)
    ensures
        result == (len1 <= len2),
{
    len1 <= len2
}

#[verifier::auto_ext_equal(assert, assert_by, ensures)]
pub proof fn lemma_prefix_free_implies_distinct(enc1: PrefixFreeEncoding, enc2: PrefixFreeEncoding)
    requires
        enc1.prefix_free_property(enc2),
        enc1.is_prefix_of(enc2),
        enc1.len() < enc2.len(),
    ensures
        enc1.encoded != enc2.encoded,
{
}

pub fn main() {
}

} // verus!
