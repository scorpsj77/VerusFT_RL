use vstd::prelude::*;

fn main() {}

verus! {

pub fn count_positive(v: &Vec<i32>) -> (count: usize)
    ensures
        count <= v.len(),
{
    let mut count = 0;
    let mut i = 0;
    while i < v.len()
        invariant
            0 <= i <= v.len(),
            count <= i,
        decreases v.len() - i,
    {
        if v[i] > 0 {
            count = count + 1;
        }
        i = i + 1;
    }
    count
}

} // verus!
