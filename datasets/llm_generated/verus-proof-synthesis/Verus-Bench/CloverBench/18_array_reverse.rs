use vstd::prelude::*;

fn main() {}
verus! {

fn array_reverse(a: &Vec<u32>) -> (b: Vec<u32>)
    requires
        a.len() <= 100,
    ensures
        b@.len() == a@.len(),
        forall|i: int| 0 <= i < a.len() ==> b[i] == a[a.len() - 1 - i],
{
    let mut b = Vec::with_capacity(a.len());
    let mut n: usize = 0;
    let len = a.len();
    while n < len
        invariant
            n <= len,
            b@.len() == n,
            len == a@.len(),
            forall|i: int| 0 <= i < n ==> b[i] == a[len - 1 - i],
        decreases len - n,
    {
        b.push(a[len - 1 - n]);
        n = n + 1;
    }
    b
}

} // verus!
