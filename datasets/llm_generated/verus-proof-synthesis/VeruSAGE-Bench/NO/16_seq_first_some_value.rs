use vstd::prelude::*;

fn main() {}

verus! {

pub fn first_some_value(v: &Vec<Option<u32>>) -> (result: Option<u32>)
    ensures
        result is Some ==> v@.contains(result),
{
    let mut i = 0;
    while i < v.len()
        invariant
            0 <= i <= v.len(),
        decreases v.len() - i,
    {
        if v[i].is_some() {
            return v[i];
        }
        i = i + 1;
    }
    None
}

} // verus!
