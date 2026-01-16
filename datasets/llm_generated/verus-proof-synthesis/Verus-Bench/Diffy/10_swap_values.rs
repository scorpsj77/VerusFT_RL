use vstd::prelude::*;
fn main() {}
verus!{
pub fn myfun(a: &mut Vec<i32>, b: &mut Vec<i32>, N: i32)
    requires
        N > 0,
        old(a).len() == N,
        old(b).len() == N,
    ensures
        forall |k:int| 0 <= k < N ==> a[k] == 4,
        forall |k:int| 0 <= k < N ==> b[k] == 4,
{
    let mut i: usize = 0;
    
    while (i < N as usize)
        invariant
            forall |k:int| 0 <= k < i ==> a[k] == 4,
            a.len() == N,
        decreases N - i,
    {
        a.set(i, 4);
        i = i + 1;
    }
    
    i = 0;
    while (i < N as usize)
        invariant
            forall |k:int| 0 <= k < i ==> b[k] == 4,
            forall |k:int| 0 <= k < N ==> a[k] == 4,
            a.len() == N,
            b.len() == N,
        decreases N - i,
    {
        b.set(i, a[i]);
        i = i + 1;
    }
}
}
