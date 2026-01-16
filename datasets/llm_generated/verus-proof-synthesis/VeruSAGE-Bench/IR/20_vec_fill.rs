use vstd::prelude::*;

fn main() {}

verus! {

pub fn vec_fill(n: usize, val: i32) -> (result: Vec<i32>)
    ensures
        result.len() == n,
        forall|i: int| 0 <= i < n ==> result@[i] == val,
{
    let mut result = Vec::new();
    let mut i = 0;
    while i < n
        invariant
            0 <= i <= n,
            result.len() == i,
            forall|j: int| 0 <= j < i ==> result@[j] == val,
        decreases n - i,
    {
        result.push(val);
        i = i + 1;
    }
    result
}

} // verus!
