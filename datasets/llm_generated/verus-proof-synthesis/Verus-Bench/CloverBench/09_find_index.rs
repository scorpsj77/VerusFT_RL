use vstd::prelude::*;

fn main() {}
verus! {

fn find_index(a: &Vec<i32>, val: i32) -> (idx: Option<usize>)
    ensures
        match idx {
            Some(i) => i < a.len() && a[i as int] == val && forall|j: int| 0 <= j < i ==> a[j] != val,
            None => forall|i: int| 0 <= i < a.len() ==> a[i] != val,
        }
{
    let mut n: usize = 0;
    while n < a.len()
        invariant
            n <= a.len(),
            forall|i: int| 0 <= i < n ==> a[i] != val,
        decreases a.len() - n,
    {
        if a[n] == val {
            return Some(n);
        }
        n = n + 1;
    }
    None
}

} // verus!
