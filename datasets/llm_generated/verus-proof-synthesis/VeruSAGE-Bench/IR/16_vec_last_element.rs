use vstd::prelude::*;

fn main() {}

verus! {

pub fn vec_get_last(v: &Vec<i32>) -> (result: Option<i32>)
    ensures
        v.len() > 0 ==> result is Some && result.unwrap() == v@[v@.len() - 1],
        v.len() == 0 ==> result is None,
{
    if v.len() > 0 {
        Some(v[v.len() - 1])
    } else {
        None
    }
}

pub fn vec_remove_last(v: &mut Vec<i32>) -> (elem: Option<i32>)
    ensures
        old(v).len() > 0 ==> elem is Some && v@ == old(v)@.drop_last() && v.len() == old(v).len() - 1,
        old(v).len() == 0 ==> elem is None && v@ == old(v)@,
{
    v.pop()
}

} // verus!
