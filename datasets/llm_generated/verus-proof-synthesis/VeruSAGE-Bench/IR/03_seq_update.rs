use vstd::prelude::*;

fn main() {}

verus! {

pub fn vec_update_checked<T>(v: &mut Vec<T>, i: usize, val: T) -> (result: bool)
    ensures
        result ==> v.len() == old(v).len() && v@ == old(v)@.update(i as int, val),
        !result ==> v == old(v),
{
    if i < v.len() {
        v.set(i, val);
        true
    } else {
        false
    }
}

} // verus!
