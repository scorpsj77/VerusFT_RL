use vstd::prelude::*;

fn main() {}

verus! {

pub fn filter_some_values(v: &Vec<Option<u32>>) -> (result: Vec<u32>)
    ensures
        forall|i: int| 0 <= i < result.len() ==> v@.contains(Some(result@[i])),
{
    let mut result = Vec::new();
    let mut i = 0;
    while i < v.len()
        invariant
            0 <= i <= v.len(),
            forall|j: int| 0 <= j < result.len() ==> v@.contains(Some(result@[j])),
        decreases v.len() - i,
    {
        match v[i] {
            Some(val) => result.push(val),
            None => {},
        }
        i = i + 1;
    }
    result
}

} // verus!
