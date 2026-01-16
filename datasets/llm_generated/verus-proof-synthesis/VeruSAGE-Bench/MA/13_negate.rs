use vstd::prelude::*;

fn main() {}

verus! {

pub fn negate(x: i32) -> (result: i32)
    requires
        x != i32::MIN,
    ensures
        result == -x,
{
    -x
}

} // verus!
