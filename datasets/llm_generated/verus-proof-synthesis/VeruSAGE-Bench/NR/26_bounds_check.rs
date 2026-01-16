use vstd::prelude::*;

fn main() {}

verus! {

pub fn is_in_bounds(value: u64, lower: u64, upper: u64) -> (result: bool)
    requires
        lower <= upper,
    ensures
        result <==> (lower <= value && value < upper),
{
    lower <= value && value < upper
}

} // verus!
