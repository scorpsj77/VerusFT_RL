use vstd::prelude::*;

fn main() {}

verus! {

pub fn find_first_some(v: &Vec<Option<u32>>) -> (result: Option<usize>)
    ensures
        result is Some ==> result.unwrap() < v.len() && v@[result.unwrap() as int] is Some,
{
    let mut i = 0;
    while i < v.len()
        invariant
            0 <= i <= v.len(),
        decreases v.len() - i,
    {
        if v[i].is_some() {
            return Some(i);
        }
        i = i + 1;
    }
    None
}

} // verus!
