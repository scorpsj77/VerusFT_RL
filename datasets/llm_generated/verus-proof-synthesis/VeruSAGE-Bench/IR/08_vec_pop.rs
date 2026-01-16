use vstd::prelude::*;

fn main() {}

verus! {

pub fn vec_pop_some<T>(v: &mut Vec<T>) -> (result: Option<T>)
    requires
        old(v).len() > 0,
    ensures
        result is Some,
        v.len() == old(v).len() - 1,
        v@ + seq![result.unwrap()] == old(v)@,
{
    v.pop()
}

} // verus!
