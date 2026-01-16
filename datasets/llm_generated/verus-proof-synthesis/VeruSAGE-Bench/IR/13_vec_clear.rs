use vstd::prelude::*;

fn main() {}

verus! {

pub fn vec_clear<T>(v: &mut Vec<T>)
    ensures
        v.len() == 0,
        v@ == Seq::<T>::empty(),
{
    v.clear();
}

} // verus!
