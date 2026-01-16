use vstd::prelude::*;

fn main() {}

verus! {

pub fn vec_len_push<T>(v: &mut Vec<T>, elem: T)
    ensures
        v.len() == old(v).len() + 1,
        v@ == old(v)@.push(elem),
{
    v.push(elem);
}

} // verus!
