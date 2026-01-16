use vstd::prelude::*;

fn main() {}

verus! {

pub fn vec_min(v: &Vec<i32>) -> (result: Option<i32>)
    requires
        v.len() > 0,
    ensures
        result is Some,
        forall|i: int| 0 <= i < v.len() ==> result.unwrap() <= v@[i],
        exists|i: int| 0 <= i < v.len() && v@[i] == result.unwrap(),
{
    let mut min = v[0];
    let mut idx = 1;
    while idx < v.len()
        invariant
            0 < idx <= v.len(),
            forall|i: int| 0 <= i < idx ==> min <= v@[i],
            exists|i: int| 0 <= i < idx && v@[i] == min,
        decreases v.len() - idx,
    {
        if v[idx] < min {
            min = v[idx];
        }
        idx = idx + 1;
    }
    Some(min)
}

} // verus!
