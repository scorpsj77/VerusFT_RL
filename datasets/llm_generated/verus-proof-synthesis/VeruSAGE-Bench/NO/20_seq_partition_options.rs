use vstd::prelude::*;

fn main() {}

verus! {

pub fn partition_options(v: &Vec<Option<u32>>) -> (result: (Vec<u32>, usize))
    ensures
        result.1 <= v.len(),
{
    let mut values = Vec::new();
    let mut none_count = 0;
    let mut i = 0;
    while i < v.len()
        invariant
            0 <= i <= v.len(),
            none_count <= i,
        decreases v.len() - i,
    {
        match v[i] {
            Some(val) => values.push(val),
            None => none_count = none_count + 1,
        }
        i = i + 1;
    }
    (values, none_count)
}

} // verus!
