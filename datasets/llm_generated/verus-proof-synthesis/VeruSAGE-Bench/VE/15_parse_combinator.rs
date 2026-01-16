use vstd::prelude::*;
verus! {

pub struct ParseCombinator<T, U> {
    pub first: T,
    pub second: U,
}

pub struct CombinedParser {
    pub first_consumed: nat,
    pub second_consumed: nat,
}

impl CombinedParser {
    pub open spec fn total_consumed(self) -> nat {
        self.first_consumed + self.second_consumed
    }

    pub open spec fn both_productive(self) -> bool {
        self.first_consumed > 0 && self.second_consumed > 0
    }

    pub open spec fn combined_productive(self) -> bool {
        self.both_productive() ==> self.total_consumed() > 0
    }
}

pub fn check_both_consumed(first: u64, second: u64) -> (result: bool)
    ensures
        result == (first > 0 && second > 0),
{
    first > 0 && second > 0
}

pub fn sum_consumed(first: u64, second: u64) -> (result: u64)
    requires
        first <= u64::MAX - second,
    ensures
        result == first + second,
{
    first + second
}

#[verifier::auto_ext_equal(assert, assert_by, ensures)]
pub proof fn lemma_combined_parser_productive(parser: CombinedParser)
    requires
        parser.both_productive(),
    ensures
        parser.total_consumed() > 0,
{
}

pub fn main() {
}

} // verus!
