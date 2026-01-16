use vstd::prelude::*;

fn main() {}

verus! {

pub fn clamp(value: i64, min: i64, max: i64) -> (result: i64)
    requires
        min <= max,
    ensures
        result >= min,
        result <= max,
        (value >= min && value <= max) ==> result == value,
{
    if value < min {
        min
    } else if value > max {
        max
    } else {
        value
    }
}

} // verus!
