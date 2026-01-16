use vstd::prelude::*;

fn main() {}

verus! {

pub fn is_multiple_of(value: u64, divisor: u64) -> (result: bool)
    requires
        divisor > 0,
    ensures
        result <==> value % divisor == 0,
{
    value % divisor == 0
}

} // verus!
