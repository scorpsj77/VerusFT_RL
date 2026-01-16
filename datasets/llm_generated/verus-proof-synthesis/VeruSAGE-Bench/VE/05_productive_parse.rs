use vstd::prelude::*;
verus! {

pub struct ProductiveParser {
    pub min_consume: nat,
}

impl ProductiveParser {
    pub open spec fn is_productive(self) -> bool {
        self.min_consume > 0
    }

    pub open spec fn parse_consumes(self, bytes: Seq<u8>) -> nat
        recommends
            bytes.len() >= self.min_consume,
    {
        self.min_consume
    }

    pub open spec fn productive_property(self, bytes: Seq<u8>) -> bool {
        bytes.len() >= self.min_consume ==> self.parse_consumes(bytes) > 0
    }
}

pub open spec fn parser_makes_progress(consumed: nat) -> bool {
    consumed > 0
}

pub fn check_min_consume_positive(min_consume: u64) -> (result: bool)
    ensures
        result == (min_consume > 0),
{
    min_consume > 0
}

#[verifier::auto_ext_equal(assert, assert_by, ensures)]
pub proof fn lemma_productive_parser_makes_progress(parser: ProductiveParser, bytes: Seq<u8>)
    requires
        parser.is_productive(),
        bytes.len() >= parser.min_consume,
    ensures
        parser_makes_progress(parser.parse_consumes(bytes)),
{
}

pub fn main() {
}

} // verus!
