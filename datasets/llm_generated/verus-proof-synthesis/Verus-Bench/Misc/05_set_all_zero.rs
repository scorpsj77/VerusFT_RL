use vstd::prelude::*;
fn main() {}

verus! {
pub fn set_all_zero(x: &mut Vec<i32>)
    ensures
        x@.len() == old(x)@.len(),
        forall |k: int| 0 <= k < x.len() ==> x@[k] == 0,
{
    let mut i: usize = 0;
    let xlen: usize = x.len();
    while i < xlen
        invariant
            xlen == x.len(),
            forall |k: int| 0 <= k < i ==> x[k] == 0,
        decreases xlen - i,
    {
        x.set(i, 0);
        i = i + 1;
    }
}
}
