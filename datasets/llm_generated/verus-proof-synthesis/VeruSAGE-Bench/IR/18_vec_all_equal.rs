use vstd::prelude::*;

fn main() {}

verus! {

pub fn vec_all_equal(v: &Vec<i32>, val: i32) -> (result: bool)
    ensures
        result <==> forall|i: int| 0 <= i < v.len() ==> v@[i] == val,
{
    let mut i = 0;
    while i < v.len()
        invariant
            0 <= i <= v.len(),
            forall|j: int| 0 <= j < i ==> v@[j] == val,
        decreases v.len() - i,
    {
        if v[i] != val {
            return false;
        }
        i = i + 1;
    }
    true
}

} // verus!
