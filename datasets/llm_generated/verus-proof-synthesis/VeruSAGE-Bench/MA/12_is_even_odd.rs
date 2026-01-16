use vstd::prelude::*;

fn main() {}

verus! {

pub fn is_even(n: u64) -> (result: bool)
    ensures
        result <==> n % 2 == 0,
{
    n % 2 == 0
}

pub fn is_odd(n: u64) -> (result: bool)
    ensures
        result <==> n % 2 == 1,
{
    n % 2 == 1
}

} // verus!
