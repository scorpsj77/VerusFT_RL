use vstd::prelude::*;
fn main() {}
verus!{
pub fn myfun(a: &mut Vec<i32>, b: &mut Vec<i32>, N: i32)
    requires
        N > 0,
        old(a).len() == N,
        old(b).len() == N,
    ensures
        forall |k:int| 0 <= k < N ==> a[k] == b[k],
{
    let mut i: usize = 0;
    
    while (i < N as usize)
        invariant
            forall |k:int| 0 <= k < i ==> b[k] == 7,
            b.len() == N,
        decreases N - i,
    {
        b.set(i, 7);
        i = i + 1;
    }
    
    i = 0;
    while (i < N as usize)
        invariant
            forall |k:int| 0 <= k < i ==> a[k] == b[k],
            forall |k:int| 0 <= k < N ==> b[k] == 7,
            a.len() == N,
            b.len() == N,
        decreases N - i,
    {
        a.set(i, b[i]);
        i = i + 1;
    }
}
}
