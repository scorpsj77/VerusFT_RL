use vstd::prelude::*;

fn main() {}

verus! {

pub fn vec_merge_i32(v1: &Vec<i32>, v2: &Vec<i32>) -> (result: Vec<i32>)
    ensures
        result.len() == v1.len() + v2.len(),
        result@ == v1@ + v2@,
{
    let mut result = Vec::new();
    let mut i = 0;
    while i < v1.len()
        invariant
            0 <= i <= v1.len(),
            result@ == v1@.subrange(0, i as int),
        decreases v1.len() - i,
    {
        result.push(v1[i]);
        i = i + 1;
    }
    let mut j = 0;
    while j < v2.len()
        invariant
            0 <= j <= v2.len(),
            result@ == v1@ + v2@.subrange(0, j as int),
        decreases v2.len() - j,
    {
        result.push(v2[j]);
        j = j + 1;
    }
    result
}

} // verus!
