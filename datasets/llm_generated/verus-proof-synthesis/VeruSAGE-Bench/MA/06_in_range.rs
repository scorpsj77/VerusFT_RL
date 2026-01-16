use vstd::prelude::*;

fn main() {}

verus! {

pub fn in_range(x: i64, min: i64, max: i64) -> (result: bool)
    requires
        min <= max,
    ensures
        result <==> (x >= min && x <= max),
{
    x >= min && x <= max
}

} // verus!
