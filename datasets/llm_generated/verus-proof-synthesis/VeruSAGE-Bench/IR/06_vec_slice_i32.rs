use vstd::prelude::*;

fn main() {}

verus! {

pub fn vec_slice_i32(v: &Vec<i32>, start: usize, end: usize) -> (result: Vec<i32>)
    requires
        start <= end,
        end <= v.len(),
    ensures
        result@ == v@.subrange(start as int, end as int),
        result.len() == end - start,
{
    let mut result = Vec::new();
    let mut i = start;
    while i < end
        invariant
            start <= i <= end,
            end <= v.len(),
            result@ == v@.subrange(start as int, i as int),
        decreases end - i,
    {
        result.push(v[i]);
        i = i + 1;
    }
    result
}

} // verus!
