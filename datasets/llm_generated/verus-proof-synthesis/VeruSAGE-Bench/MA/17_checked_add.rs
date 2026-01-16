use vstd::prelude::*;

fn main() {}

verus! {

pub fn checked_add(a: u64, b: u64) -> (result: Option<u64>)
    ensures
        result is Some ==> result.unwrap() == a + b,
        result is None ==> a + b > u64::MAX,
{
    if a > u64::MAX - b {
        None
    } else {
        Some(a + b)
    }
}

} // verus!
