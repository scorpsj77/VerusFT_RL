use vstd::prelude::*;

fn main() {}

verus! {

pub fn replace_none_with_zero(v: &Vec<Option<u32>>) -> (result: Vec<u32>)
    ensures
        result.len() == v.len(),
{
    let mut result = Vec::new();
    let mut i = 0;
    while i < v.len()
        invariant
            0 <= i <= v.len(),
            result.len() == i,
        decreases v.len() - i,
    {
        let val = match v[i] {
            Some(x) => x,
            None => 0,
        };
        result.push(val);
        i = i + 1;
    }
    result
}

} // verus!
