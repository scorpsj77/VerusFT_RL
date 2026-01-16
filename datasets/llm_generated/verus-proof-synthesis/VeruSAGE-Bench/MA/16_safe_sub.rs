use vstd::prelude::*;

fn main() {}

verus! {

pub fn safe_subtract(a: u64, b: u64) -> (result: Option<u64>)
    ensures
        result is Some ==> result.unwrap() == a - b,
        result is None ==> a < b,
{
    if a >= b {
        Some(a - b)
    } else {
        None
    }
}

} // verus!
