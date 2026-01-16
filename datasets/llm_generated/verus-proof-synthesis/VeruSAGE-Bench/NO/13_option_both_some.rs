use vstd::prelude::*;

fn main() {}

verus! {

pub fn both_some(opt1: &Option<u32>, opt2: &Option<u32>) -> (result: bool)
    ensures
        result <==> (opt1 is Some && opt2 is Some),
{
    opt1.is_some() && opt2.is_some()
}

} // verus!
