use vstd::prelude::*;

fn main() {}

verus! {

pub fn safe_increment(x: u64) -> (result: Option<u64>)
    ensures
        result is Some ==> result.unwrap() == x + 1,
        result is None ==> x == u64::MAX,
{
    if x < u64::MAX {
        Some(x + 1)
    } else {
        None
    }
}

} // verus!
