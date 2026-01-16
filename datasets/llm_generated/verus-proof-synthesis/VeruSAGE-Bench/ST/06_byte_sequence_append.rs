use vstd::prelude::*;
verus! {

pub struct ByteBuffer {
    pub data: Seq<u8>,
}

impl ByteBuffer {
    pub open spec fn len(self) -> nat {
        self.data.len()
    }

    pub open spec fn append(self, other: Seq<u8>) -> Seq<u8> {
        self.data.add(other)
    }

    pub open spec fn can_append(self, other: Seq<u8>) -> bool {
        self.len() + other.len() <= u64::MAX
    }
}

pub open spec fn append_byte_spec(buffer: ByteBuffer, byte: u8) -> ByteBuffer
    recommends
        buffer.len() < u64::MAX,
{
    ByteBuffer { data: buffer.data.push(byte) }
}

pub fn check_can_append(len: u64) -> (result: bool)
    ensures
        result == (len < u64::MAX),
{
    len < u64::MAX
}

#[verifier::auto_ext_equal(assert, assert_by, ensures)]
pub proof fn lemma_append_length(buf: ByteBuffer, byte: u8)
    requires
        buf.len() < u64::MAX,
    ensures
        buf.data.push(byte).len() == buf.len() + 1,
{
}

#[verifier::auto_ext_equal(assert, assert_by, ensures)]
pub proof fn lemma_append_preserves_prefix(buf: ByteBuffer, byte: u8)
    requires
        buf.len() < u64::MAX,
    ensures
        forall|i: int| 0 <= i < buf.len() ==> buf.data.push(byte)[i] == buf.data[i],
{
}

pub fn main() {
}

} // verus!
