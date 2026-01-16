use vstd::prelude::*;
verus! {

pub struct SimpleCodec {
    pub value: u8,
}

impl SimpleCodec {
    pub open spec fn serialize(self) -> Seq<u8> {
        seq![self.value]
    }

    pub open spec fn can_parse(bytes: Seq<u8>) -> bool {
        bytes.len() > 0
    }

    pub open spec fn parse(bytes: Seq<u8>) -> Option<SimpleCodec>
        recommends
            Self::can_parse(bytes),
    {
        if bytes.len() > 0 {
            Some(SimpleCodec { value: bytes[0] })
        } else {
            None
        }
    }

    pub open spec fn surjective_property(bytes: Seq<u8>) -> bool {
        Self::can_parse(bytes) ==> (exists|c: SimpleCodec| c.serialize() == bytes)
    }
}

pub fn check_can_parse(len: u64) -> (result: bool)
    ensures
        result == (len > 0),
{
    len > 0
}

#[verifier::auto_ext_equal(assert, assert_by, ensures)]
pub proof fn lemma_parse_surjective(bytes: Seq<u8>)
    requires
        SimpleCodec::can_parse(bytes),
        bytes.len() == 1,
    ensures
        exists|c: SimpleCodec| c.serialize() == bytes,
{
    let c = SimpleCodec { value: bytes[0] };
    assert(c.serialize() == bytes);
}

pub fn main() {
}

} // verus!
