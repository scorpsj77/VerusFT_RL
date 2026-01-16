use vstd::prelude::*;
fn main() {}

verus! {
pub fn clamp_all(x: &mut Vec<i32>, max_val: i32)
    ensures
        x@.len() == old(x)@.len(),
        forall |k: int| 0 <= k < x.len() ==> x@[k] <= max_val,
{
    let mut i: usize = 0;
    let xlen: usize = x.len();
    while i < xlen
        invariant
            xlen == x.len(),
            forall |k: int| 0 <= k < i ==> x[k] <= max_val,
        decreases xlen - i,
    {
        if x[i] > max_val {
            x.set(i, max_val);
        }
        i = i + 1;
    }
}
}
