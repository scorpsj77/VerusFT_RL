use vstd::prelude::*;

fn main() {}
verus! {

fn contains_value(a: &Vec<i32>, val: i32) -> (found: bool)
    ensures
        found == exists|i: int| 0 <= i < a.len() && a[i] == val,
{
    let mut n: usize = 0;
    while n < a.len()
        invariant
            n <= a.len(),
            forall|i: int| 0 <= i < n ==> a[i] != val,
        decreases a.len() - n,
    {
        if a[n] == val {
            return true;
        }
        n = n + 1;
    }
    false
}

} // verus!
