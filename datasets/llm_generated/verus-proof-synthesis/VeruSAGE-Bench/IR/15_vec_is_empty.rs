use vstd::prelude::*;

fn main() {}

verus! {

pub fn vec_is_empty<T>(v: &Vec<T>) -> (result: bool)
    ensures
        result <==> v.len() == 0,
{
    v.len() == 0
}

} // verus!
