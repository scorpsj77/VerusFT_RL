use vstd::prelude::*;
verus! {

pub struct ByteOrder {
    pub bytes: Seq<u8>,
}

impl ByteOrder {
    pub open spec fn len(self) -> nat {
        self.bytes.len()
    }

    pub open spec fn reverse(self) -> ByteOrder {
        ByteOrder {
            bytes: Seq::new(self.len(), |i: int| self.bytes[self.len() - 1 - i])
        }
    }

    pub open spec fn reverse_preserves_length(self) -> bool {
        self.reverse().len() == self.len()
    }

    pub open spec fn double_reverse_identity(self) -> bool {
        self.reverse().reverse().bytes == self.bytes
    }
}

pub fn check_nonempty(len: u64) -> (result: bool)
    ensures
        result == (len > 0),
{
    len > 0
}

#[verifier::auto_ext_equal(assert, assert_by, ensures)]
pub proof fn lemma_reverse_preserves_length(order: ByteOrder)
    ensures
        order.reverse_preserves_length(),
{
}

#[verifier::auto_ext_equal(assert, assert_by, ensures)]
pub proof fn lemma_double_reverse_identity(order: ByteOrder)
    ensures
        order.double_reverse_identity(),
{
}

pub fn main() {
}

} // verus!
