use vstd::prelude::*;

fn main() {}

verus! {

pub fn safe_decrement(x: u64) -> (result: Option<u64>)
    ensures
        result is Some ==> result.unwrap() == x - 1,
        result is None ==> x == 0,
{
    if x > 0 {
        Some(x - 1)
    } else {
        None
    }
}

} // verus!
