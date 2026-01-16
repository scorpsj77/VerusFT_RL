use vstd::prelude::*;
fn main() {}

verus! {
pub fn negate_all(x: &mut Vec<i32>)
    requires
        forall |k: int| 0 <= k < old(x).len() ==> old(x)[k] > -0x7FFF_FFFF,
    ensures
        x@.len() == old(x)@.len(),
        forall |k: int| 0 <= k < x.len() ==> #[trigger] x@[k] == -old(x)@[k],
{
    let mut i: usize = 0;
    let xlen: usize = x.len();
    while i < xlen
        invariant
            xlen == x.len(),
            forall |k: int| 0 <= k < i ==> #[trigger] x[k] == -old(x)[k],
            forall |k: int| i <= k < xlen ==> x[k] == old(x)[k],
            forall |k: int| 0 <= k < xlen ==> old(x)[k] > -0x7FFF_FFFF,
        decreases xlen - i,
    {
        x.set(i, -x[i]);
        i = i + 1;
    }
}
}
