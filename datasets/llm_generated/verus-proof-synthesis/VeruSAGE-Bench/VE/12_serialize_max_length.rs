use vstd::prelude::*;
verus! {

pub struct BoundedSerializer {
    pub max_length: nat,
    pub current: Seq<u8>,
}

impl BoundedSerializer {
    pub open spec fn len(self) -> nat {
        self.current.len()
    }

    pub open spec fn can_append(self) -> bool {
        self.len() < self.max_length
    }

    pub open spec fn append_byte(self, byte: u8) -> BoundedSerializer
        recommends
            self.can_append(),
    {
        BoundedSerializer {
            max_length: self.max_length,
            current: self.current.push(byte),
        }
    }

    pub open spec fn within_limit(self) -> bool {
        self.len() <= self.max_length
    }
}

pub fn check_can_append(current_len: u64, max_len: u64) -> (result: bool)
    ensures
        result == (current_len < max_len),
{
    current_len < max_len
}

#[verifier::auto_ext_equal(assert, assert_by, ensures)]
pub proof fn lemma_append_preserves_bound(serializer: BoundedSerializer, byte: u8)
    requires
        serializer.within_limit(),
        serializer.can_append(),
    ensures
        serializer.append_byte(byte).within_limit(),
{
}

#[verifier::auto_ext_equal(assert, assert_by, ensures)]
pub proof fn lemma_append_increases_length(serializer: BoundedSerializer, byte: u8)
    requires
        serializer.can_append(),
    ensures
        serializer.append_byte(byte).len() == serializer.len() + 1,
{
}

pub fn main() {
}

} // verus!
