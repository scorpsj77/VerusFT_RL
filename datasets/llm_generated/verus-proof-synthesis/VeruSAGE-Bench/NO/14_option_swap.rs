use vstd::prelude::*;

fn main() {}

verus! {

pub fn swap_options(opt1: &mut Option<u32>, opt2: &mut Option<u32>)
    ensures
        opt1 == old(opt2),
        opt2 == old(opt1),
{
    let temp = *opt1;
    *opt1 = *opt2;
    *opt2 = temp;
}

} // verus!
