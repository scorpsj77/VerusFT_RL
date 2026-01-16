use vstd::prelude::*;

fn main() {}

verus! {

pub fn vec_append_all_i32(dest: &mut Vec<i32>, src: &Vec<i32>)
    ensures
        dest.len() == old(dest).len() + src.len(),
        dest@ == old(dest)@ + src@,
{
    let mut i = 0;
    while i < src.len()
        invariant
            0 <= i <= src.len(),
            dest.len() == old(dest).len() + i,
            dest@ == old(dest)@ + src@.subrange(0, i as int),
        decreases src.len() - i,
    {
        dest.push(src[i]);
        i = i + 1;
    }
}

} // verus!
