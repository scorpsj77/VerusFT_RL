use vstd::prelude::*;
fn main() {}
verus!{
pub fn myfun(a: &mut Vec<i32>, result: &mut Vec<i32>, N: i32)
    requires
        N > 0,
        old(a).len() == N,
        old(result).len() == 1,
    ensures
        result[0] == N,
{
    let mut i: usize = 0;
    result.set(0, 0);
    
    while (i < N as usize)
        invariant
            forall |k:int| 0 <= k < i ==> a[k] == 1,
            a.len() == N,
        decreases N - i,
    {
        a.set(i, 1);
        i = i + 1;
    }
    
    i = 0;
    while (i < N as usize)
        invariant
            i <= N,
            forall |k:int| 0 <= k < N ==> a[k] == 1,
            a.len() == N,
            result[0] == i,
            result.len() == 1,
        decreases N - i,
    {
        result.set(0, result[0] + a[i]);
        i = i + 1;
    }
}
}
