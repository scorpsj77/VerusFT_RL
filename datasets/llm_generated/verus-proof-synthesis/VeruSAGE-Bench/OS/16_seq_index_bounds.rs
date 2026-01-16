use vstd::prelude::*;

fn main() {}

verus! {

pub open spec fn seq_len<T>(s: Seq<T>) -> nat {
    s.len()
}

pub fn is_valid_seq_index(len: usize, idx: usize) -> (result: bool)
    ensures
        result <==> idx < len,
{
    idx < len
}

pub fn get_safe_index(len: usize, idx: usize) -> (result: Option<usize>)
    ensures
        result.is_some() <==> idx < len,
        result.is_some() ==> result.unwrap() == idx,
{
    if idx < len {
        Some(idx)
    } else {
        None
    }
}

pub fn checked_index_add(idx: usize, offset: usize, max: usize) -> (result: Option<usize>)
    ensures
        result.is_some() <==> (idx <= usize::MAX - offset && idx + offset < max),
        result.is_some() ==> result.unwrap() == idx + offset,
{
    if idx <= usize::MAX - offset && idx + offset < max {
        Some(idx + offset)
    } else {
        None
    }
}

} // verus!
