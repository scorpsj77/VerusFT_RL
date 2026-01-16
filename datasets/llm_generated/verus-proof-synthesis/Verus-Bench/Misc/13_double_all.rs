use vstd::prelude::*;
fn main() {}

verus! {
pub fn double_all(x: &mut Vec<i32>)
    requires
        forall |k: int| 0 <= k < old(x).len() ==> old(x)[k] <= 0x3FFF_FFFF && old(x)[k] >= -0x4000_0000,
    ensures
        x@.len() == old(x)@.len(),
        forall |k: int| 0 <= k < x.len() ==> #[trigger] x@[k] == old(x)@[k] * 2,
{
    let mut i: usize = 0;
    let xlen: usize = x.len();
    while i < xlen
        invariant
            xlen == x.len(),
            forall |k: int| 0 <= k < i ==> #[trigger] x[k] == old(x)[k] * 2,
            forall |k: int| i <= k < xlen ==> x[k] == old(x)[k],
            forall |k: int| 0 <= k < xlen ==> old(x)[k] <= 0x3FFF_FFFF && old(x)[k] >= -0x4000_0000,
        decreases xlen - i,
    {
        x.set(i, x[i] * 2);
        i = i + 1;
    }
}
}
