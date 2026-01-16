use vstd::prelude::*;
verus! {

pub enum ParseResult<T> {
    Success(T, nat),
    Error,
}

pub struct Parser {
    pub input: Seq<u8>,
}

impl Parser {
    pub open spec fn len(self) -> nat {
        self.input.len()
    }

    pub open spec fn is_valid_offset(self, offset: nat) -> bool {
        offset <= self.len()
    }

    pub open spec fn parse_success<T>(result: ParseResult<T>) -> bool {
        matches!(result, ParseResult::Success(_, _))
    }

    pub open spec fn parse_error<T>(result: ParseResult<T>) -> bool {
        matches!(result, ParseResult::Error)
    }
}

pub open spec fn parse_consumed_bytes<T>(result: ParseResult<T>) -> nat {
    match result {
        ParseResult::Success(_, consumed) => consumed,
        ParseResult::Error => 0,
    }
}

pub fn is_parse_success(has_value: bool) -> (result: bool)
    ensures
        result == has_value,
{
    has_value
}

#[verifier::auto_ext_equal(assert, assert_by, ensures)]
pub proof fn lemma_parse_success_has_consumed<T>(result: ParseResult<T>)
    requires
        Parser::parse_success(result),
    ensures
        parse_consumed_bytes(result) >= 0,
{
}

pub fn main() {
}

} // verus!
