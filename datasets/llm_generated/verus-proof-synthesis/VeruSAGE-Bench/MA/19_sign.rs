use vstd::prelude::*;

fn main() {}

verus! {

pub fn sign(n: i64) -> (result: i8)
    ensures
        n > 0 ==> result == 1,
        n == 0 ==> result == 0,
        n < 0 ==> result == -1,
{
    if n > 0 {
        1
    } else if n < 0 {
        -1
    } else {
        0
    }
}

} // verus!
