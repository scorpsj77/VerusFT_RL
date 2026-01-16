use vstd::prelude::*;

fn main() {}

verus! {

pub fn is_less_than(a: i64, b: i64) -> (result: bool)
    ensures
        result <==> a < b,
{
    a < b
}

pub fn is_greater_equal(a: i64, b: i64) -> (result: bool)
    ensures
        result <==> a >= b,
{
    a >= b
}

} // verus!
