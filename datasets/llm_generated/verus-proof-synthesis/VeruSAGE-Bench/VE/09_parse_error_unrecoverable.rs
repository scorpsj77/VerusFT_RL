use vstd::prelude::*;
verus! {

pub enum ParseError {
    Unrecoverable,
    Recoverable,
}

pub struct ErrorContext {
    pub error: ParseError,
}

impl ErrorContext {
    pub open spec fn is_unrecoverable(self) -> bool {
        matches!(self.error, ParseError::Unrecoverable)
    }

    pub open spec fn is_recoverable(self) -> bool {
        matches!(self.error, ParseError::Recoverable)
    }

    pub open spec fn cannot_continue(self) -> bool {
        self.is_unrecoverable()
    }
}

pub open spec fn error_stops_parsing(ctx: ErrorContext) -> bool {
    ctx.is_unrecoverable() ==> ctx.cannot_continue()
}

pub fn is_error_unrecoverable(is_unrecoverable: bool) -> (result: bool)
    ensures
        result == is_unrecoverable,
{
    is_unrecoverable
}

#[verifier::auto_ext_equal(assert, assert_by, ensures)]
pub proof fn lemma_unrecoverable_error_stops(ctx: ErrorContext)
    requires
        ctx.is_unrecoverable(),
    ensures
        ctx.cannot_continue(),
{
}

pub fn main() {
}

} // verus!
