use vstd::prelude::*;
fn main() {}
verus!{
pub fn myfun(a: &mut Vec<i32>, flag: &mut Vec<i32>, N: i32)
    requires
        N > 0,
        old(a).len() == N,
        old(flag).len() == 1,
    ensures
        flag[0] == 1,
{
    let mut i: usize = 0;
    
    while (i < N as usize)
        invariant
            forall |k:int| 0 <= k < i ==> a[k] == 0,
            a.len() == N,
        decreases N - i,
    {
        a.set(i, 0);
        i = i + 1;
    }
    
    i = 0;
    flag.set(0, 1);
    while (i < N as usize)
        invariant
            i <= N,
            forall |k:int| 0 <= k < N ==> a[k] == 0,
            a.len() == N,
            flag[0] == 1,
            flag.len() == 1,
        decreases N - i,
    {
        if (a[i] == 0) {
            flag.set(0, flag[0]);
        }
        i = i + 1;
    }
}
}
