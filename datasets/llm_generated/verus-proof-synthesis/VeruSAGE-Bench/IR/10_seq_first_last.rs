use vstd::prelude::*;

fn main() {}

verus! {

pub fn vec_first_last<T>(v: &Vec<T>) -> (result: Option<(&T, &T)>)
    ensures
        v.len() > 0 ==> result is Some && result.unwrap().0 == v@.first() && result.unwrap().1 == v@.last(),
        v.len() == 0 ==> result is None,
{
    if v.len() > 0 {
        Some((&v[0], &v[v.len() - 1]))
    } else {
        None
    }
}

pub fn vec_get_first<T>(v: &Vec<T>) -> (result: Option<&T>)
    ensures
        v.len() > 0 ==> result is Some && result.unwrap() == v@[0],
        v.len() == 0 ==> result is None,
{
    if v.len() > 0 {
        Some(&v[0])
    } else {
        None
    }
}

} // verus!
