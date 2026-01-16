use vstd::prelude::*;
verus! {

pub struct EscapeSequence {
    pub escaped_bytes: Seq<u8>,
}

impl EscapeSequence {
    pub open spec fn is_escape_byte(byte: u8) -> bool {
        byte == 92  // backslash
    }

    pub open spec fn needs_escape(byte: u8) -> bool {
        byte == 92 || byte == 34  // backslash or quote
    }

    pub open spec fn escaped_length(data: Seq<u8>) -> nat
        decreases data.len()
    {
        if data.len() == 0 {
            0
        } else {
            let first = data[0];
            let rest_len = Self::escaped_length(data.subrange(1, data.len() as int));
            if Self::needs_escape(first) {
                2 + rest_len
            } else {
                1 + rest_len
            }
        }
    }

    pub open spec fn length_increases_with_escapes(data: Seq<u8>) -> bool {
        Self::escaped_length(data) >= data.len()
    }
}

pub fn is_escape_character(byte: u8) -> (result: bool)
    ensures
        result == (byte == 92),
{
    byte == 92
}

pub fn needs_escaping(byte: u8) -> (result: bool)
    ensures
        result == (byte == 92 || byte == 34),
{
    byte == 92 || byte == 34
}

#[verifier::auto_ext_equal(assert, assert_by, ensures)]
pub proof fn lemma_escaped_length_bounded(data: Seq<u8>)
    ensures
        EscapeSequence::length_increases_with_escapes(data),
    decreases data.len()
{
    if data.len() == 0 {
    } else {
        lemma_escaped_length_bounded(data.subrange(1, data.len() as int));
    }
}

pub fn main() {
}

} // verus!
