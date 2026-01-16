use vstd::prelude::*;
verus! {

pub struct Codec {
    pub data: u8,
}

impl Codec {
    pub open spec fn serialize(self) -> Seq<u8> {
        seq![self.data]
    }

    pub open spec fn parse(bytes: Seq<u8>) -> Option<Codec>
        recommends
            bytes.len() > 0,
    {
        if bytes.len() > 0 {
            Some(Codec { data: bytes[0] })
        } else {
            None
        }
    }

    pub open spec fn roundtrip_parse_serialize(self, bytes: Seq<u8>) -> bool {
        bytes == self.serialize() ==> Self::parse(bytes) == Some(self)
    }

    pub open spec fn roundtrip_serialize_parse(self) -> bool {
        Self::parse(self.serialize()) == Some(self)
    }
}

pub fn check_nonempty_bytes(len: u64) -> (result: bool)
    ensures
        result == (len > 0),
{
    len > 0
}

#[verifier::auto_ext_equal(assert, assert_by, ensures)]
pub proof fn lemma_serialize_parse_roundtrip(codec: Codec)
    ensures
        codec.roundtrip_serialize_parse(),
{
}

#[verifier::auto_ext_equal(assert, assert_by, ensures)]
pub proof fn lemma_parse_serialize_roundtrip(codec: Codec, bytes: Seq<u8>)
    requires
        bytes.len() > 0,
    ensures
        codec.roundtrip_parse_serialize(bytes),
{
}

pub fn main() {
}

} // verus!
