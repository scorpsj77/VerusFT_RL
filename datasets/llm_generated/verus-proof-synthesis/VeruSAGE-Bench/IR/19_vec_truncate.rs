use vstd::prelude::*;

fn main() {}

verus! {

pub fn vec_truncate<T>(v: &mut Vec<T>, len: usize)
    requires
        len <= old(v).len(),
    ensures
        v.len() == len,
        v@ == old(v)@.subrange(0, len as int),
{
    v.truncate(len);
}

} // verus!
