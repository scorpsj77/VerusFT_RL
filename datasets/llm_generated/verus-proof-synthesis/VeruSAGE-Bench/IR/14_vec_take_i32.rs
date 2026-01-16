use vstd::prelude::*;

fn main() {}

verus! {

pub fn vec_take_i32(v: &Vec<i32>, n: usize) -> (result: Vec<i32>)
    requires
        n <= v.len(),
    ensures
        result@ == v@.take(n as int),
        result.len() == n,
{
    let mut result = Vec::new();
    let mut i = 0;
    while i < n
        invariant
            0 <= i <= n,
            n <= v.len(),
            result@ == v@.subrange(0, i as int),
        decreases n - i,
    {
        result.push(v[i]);
        i = i + 1;
    }
    result
}

} // verus!
