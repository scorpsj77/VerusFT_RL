use vstd::prelude::*;
fn main() {}
verus!{
pub fn myfun(a: &mut Vec<i32>, b: &mut Vec<i32>, N: i32)
    requires
        N > 0,
        old(a).len() == N,
        old(b).len() == N,
    ensures
        forall |k:int| 0 <= k < N ==> b[k] == 10,
{
    let mut i: usize = 0;
    
    while (i < N as usize)
        invariant
            forall |k:int| 0 <= k < i ==> a[k] == 5,
            a.len() == N,
        decreases N - i,
    {
        a.set(i, 5);
        i = i + 1;
    }
    
    i = 0;
    while (i < N as usize)
        invariant
            forall |k:int| 0 <= k < i ==> b[k] == 10,
            forall |k:int| 0 <= k < N ==> a[k] == 5,
            a.len() == N,
            b.len() == N,
        decreases N - i,
    {
        b.set(i, a[i] * 2);
        i = i + 1;
    }
}
}
