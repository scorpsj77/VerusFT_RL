use vstd::prelude::*;
fn main() {}
verus!{
pub fn myfun(a: &mut Vec<i32>, N: i32)
    requires
        N > 0,
        old(a).len() == N,
    ensures
        forall |k:int| 0 <= k < N ==> a[k] == 1,
{
    let mut i: usize = 0;
    
    while (i < N as usize)
        invariant
            forall |k:int| 0 <= k < i ==> a[k] == 1,
            a.len() == N,
        decreases N - i,
    {
        if (i % 2 == 0) {
            a.set(i, 1);
        } else {
            a.set(i, 1);
        }
        i = i + 1;
    }
    
    i = 0;
    while (i < N as usize)
        invariant
            forall |k:int| 0 <= k < i ==> a[k] == 1,
            forall |k:int| 0 <= k < N ==> a[k] == 1,
            a.len() == N,
        decreases N - i,
    {
        a.set(i, a[i]);
        i = i + 1;
    }
}
}
