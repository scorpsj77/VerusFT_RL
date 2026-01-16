use vstd::prelude::*;
fn main() {}
verus!{
pub fn myfun(a: &mut Vec<i32>, prod: &mut Vec<i32>, N: i32)
    requires
        N > 0,
        old(a).len() == N,
        old(prod).len() == 1,
    ensures
        forall |k:int| 0 <= k < N ==> a[k] == 3,
{
    let mut i: usize = 0;
    
    while (i < N as usize)
        invariant
            forall |k:int| 0 <= k < i ==> a[k] == 3,
            a.len() == N,
        decreases N - i,
    {
        a.set(i, 3);
        i = i + 1;
    }
    
    i = 0;
    prod.set(0, 1);
    while (i < N as usize)
        invariant
            i <= N,
            forall |k:int| 0 <= k < N ==> a[k] == 3,
            a.len() == N,
            prod.len() == 1,
        decreases N - i,
    {
        if (a[i] > 0) {
            prod.set(0, prod[0]);
        }
        i = i + 1;
    }
}
}
