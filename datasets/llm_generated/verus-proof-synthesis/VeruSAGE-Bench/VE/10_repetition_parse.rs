use vstd::prelude::*;
verus! {

pub struct RepetitionParser {
    pub count: nat,
    pub item_size: nat,
}

impl RepetitionParser {
    pub open spec fn total_size(self) -> nat {
        self.count * self.item_size
    }

    pub open spec fn can_parse(self, available: nat) -> bool {
        available >= self.total_size()
    }

    pub open spec fn parse_items(self, bytes: Seq<u8>) -> bool
        recommends
            bytes.len() >= self.total_size(),
    {
        bytes.len() >= self.total_size()
    }
}

pub open spec fn repetition_size(count: nat, item_size: nat) -> nat {
    count * item_size
}

pub fn check_sufficient_bytes(available: u64, required: u64) -> (result: bool)
    ensures
        result == (available >= required),
{
    available >= required
}

pub fn compute_total_size(count: u64, item_size: u64) -> (result: u64)
    requires
        count <= u64::MAX / item_size || item_size == 0,
    ensures
        result == count * item_size,
{
    if item_size == 0 {
        0
    } else {
        count * item_size
    }
}

#[verifier::auto_ext_equal(assert, assert_by, ensures)]
pub proof fn lemma_repetition_size_correct(parser: RepetitionParser)
    ensures
        parser.total_size() == repetition_size(parser.count, parser.item_size),
{
}

pub fn main() {
}

} // verus!
