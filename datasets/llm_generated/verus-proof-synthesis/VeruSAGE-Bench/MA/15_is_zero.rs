use vstd::prelude::*;

fn main() {}

verus! {

pub fn is_zero(x: u64) -> (result: bool)
    ensures
        result <==> x == 0,
{
    x == 0
}

pub fn is_nonzero(x: u64) -> (result: bool)
    ensures
        result <==> x != 0,
{
    x != 0
}

} // verus!
