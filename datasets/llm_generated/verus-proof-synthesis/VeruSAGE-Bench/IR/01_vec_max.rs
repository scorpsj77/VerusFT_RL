use vstd::prelude::*;

fn main() {}

verus! {

pub fn vec_max(v: &Vec<i32>) -> (result: Option<i32>)
    requires
        v.len() > 0,
    ensures
        result is Some,
        forall|i: int| 0 <= i < v.len() ==> v@[i] <= result.unwrap(),
        exists|i: int| 0 <= i < v.len() && v@[i] == result.unwrap(),
{
    let mut max = v[0];
    let mut idx = 1;
    while idx < v.len()
        invariant
            0 < idx <= v.len(),
            forall|i: int| 0 <= i < idx ==> v@[i] <= max,
            exists|i: int| 0 <= i < idx && v@[i] == max,
        decreases v.len() - idx,
    {
        if v[idx] > max {
            max = v[idx];
        }
        idx = idx + 1;
    }
    Some(max)
}

} // verus!
