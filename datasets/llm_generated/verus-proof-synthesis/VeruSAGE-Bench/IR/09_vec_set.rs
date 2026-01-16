use vstd::prelude::*;

fn main() {}

verus! {

pub fn vec_set<T>(v: &mut Vec<T>, i: usize, val: T)
    requires
        i < old(v).len(),
    ensures
        v.len() == old(v).len(),
        v@ == old(v)@.update(i as int, val),
{
    v.set(i, val);
}

} // verus!
