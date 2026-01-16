use vstd::prelude::*;

fn main() {}

verus! {

pub fn find_index(v: &Vec<i32>, target: i32) -> (idx: Option<usize>)
    ensures
        idx is Some ==> idx.unwrap() < v.len() && v@[idx.unwrap() as int] == target,
{
    let mut i = 0;
    while i < v.len()
        invariant
            0 <= i <= v.len(),
        decreases v.len() - i,
    {
        if v[i] == target {
            return Some(i);
        }
        i = i + 1;
    }
    None
}

} // verus!
