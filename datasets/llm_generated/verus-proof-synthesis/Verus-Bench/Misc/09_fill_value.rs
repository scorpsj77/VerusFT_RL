use vstd::prelude::*;
fn main() {}

verus! {
pub fn fill_value(x: &mut Vec<i32>, value: i32)
    ensures
        x@.len() == old(x)@.len(),
        forall |k: int| 0 <= k < x.len() ==> x@[k] == value,
{
    let mut i: usize = 0;
    let xlen: usize = x.len();
    while i < xlen
        invariant
            xlen == x.len(),
            forall |k: int| 0 <= k < i ==> x[k] == value,
        decreases xlen - i,
    {
        x.set(i, value);
        i = i + 1;
    }
}
}
