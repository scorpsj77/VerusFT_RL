use vstd::prelude::*;
verus! {

pub struct Serializer {
    pub output: Seq<u8>,
}

impl Serializer {
    pub open spec fn len(self) -> nat {
        self.output.len()
    }

    pub open spec fn append(self, byte: u8) -> Serializer {
        Serializer { output: self.output.push(byte) }
    }
}

pub open spec fn serialize_u8(value: u8) -> Seq<u8> {
    seq![value]
}

pub open spec fn serialize_injective_prop(v1: u8, v2: u8) -> bool {
    (v1 == v2) ==> (serialize_u8(v1) == serialize_u8(v2))
}

pub open spec fn serialize_injective_contraposition(v1: u8, v2: u8) -> bool {
    (serialize_u8(v1) != serialize_u8(v2)) ==> (v1 != v2)
}

pub fn check_bytes_equal(b1: u8, b2: u8) -> (result: bool)
    ensures
        result == (b1 == b2),
{
    b1 == b2
}

#[verifier::auto_ext_equal(assert, assert_by, ensures)]
pub proof fn lemma_serialize_injective(v1: u8, v2: u8)
    ensures
        serialize_injective_prop(v1, v2),
{
}

#[verifier::auto_ext_equal(assert, assert_by, ensures)]
pub proof fn lemma_serialize_contraposition(v1: u8, v2: u8)
    ensures
        serialize_injective_contraposition(v1, v2),
{
}

pub fn main() {
}

} // verus!
