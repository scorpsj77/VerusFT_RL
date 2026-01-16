use vstd::prelude::*;

fn main() {}

verus! {

pub fn vec_remove_first_occurrence<T: PartialEq>(v: &mut Vec<T>, elem: &T) -> (found: bool)
    ensures
        found ==> v.len() == old(v).len() - 1,
        !found ==> v@ == old(v)@,
{
    let mut i = 0;
    while i < v.len()
        invariant
            0 <= i <= v.len(),
            v@ == old(v)@,
        decreases v.len() - i,
    {
        if v[i] == *elem {
            v.remove(i);
            return true;
        }
        i = i + 1;
    }
    false
}

} // verus!
