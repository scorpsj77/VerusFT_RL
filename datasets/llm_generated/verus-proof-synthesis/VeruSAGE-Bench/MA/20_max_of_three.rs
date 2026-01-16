use vstd::prelude::*;

fn main() {}

verus! {

pub fn max_of_three(a: i64, b: i64, c: i64) -> (result: i64)
    ensures
        result == a || result == b || result == c,
        result >= a && result >= b && result >= c,
{
    let max_ab = if a > b { a } else { b };
    if max_ab > c { max_ab } else { c }
}

} // verus!
