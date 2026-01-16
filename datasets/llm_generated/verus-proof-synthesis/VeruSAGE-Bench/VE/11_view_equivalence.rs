use vstd::prelude::*;
verus! {

pub struct ByteView {
    pub bytes: Seq<u8>,
}

impl ByteView {
    pub open spec fn view(self) -> Seq<u8> {
        self.bytes
    }

    pub open spec fn len(self) -> nat {
        self.bytes.len()
    }

    pub open spec fn view_eq(self, other: ByteView) -> bool {
        self.view() == other.view()
    }
}

pub open spec fn views_equal_implies_equal(v1: ByteView, v2: ByteView) -> bool {
    v1.view_eq(v2) ==> (v1.bytes == v2.bytes)
}

pub fn check_views_have_same_length(len1: u64, len2: u64) -> (result: bool)
    ensures
        result == (len1 == len2),
{
    len1 == len2
}

#[verifier::auto_ext_equal(assert, assert_by, ensures)]
pub proof fn lemma_view_equivalence(v1: ByteView, v2: ByteView)
    requires
        v1.view_eq(v2),
    ensures
        v1.bytes == v2.bytes,
{
}

#[verifier::auto_ext_equal(assert, assert_by, ensures)]
pub proof fn lemma_equal_views_same_length(v1: ByteView, v2: ByteView)
    requires
        v1.view_eq(v2),
    ensures
        v1.len() == v2.len(),
{
}

pub fn main() {
}

} // verus!
