use vstd::prelude::*;

fn main() {}

verus! {

pub fn any_some(v: &Vec<Option<u32>>) -> (result: bool)
    ensures
        result <==> exists|i: int| 0 <= i < v.len() && v@[i] is Some,
{
    let mut i = 0;
    while i < v.len()
        invariant
            0 <= i <= v.len(),
            forall|j: int| 0 <= j < i ==> v@[j] is None,
        decreases v.len() - i,
    {
        if v[i].is_some() {
            return true;
        }
        i = i + 1;
    }
    false
}

} // verus!
