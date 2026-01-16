use vstd::prelude::*;

fn main() {}

verus! {

pub fn option_or_else(opt1: Option<u64>, opt2: Option<u64>) -> (result: Option<u64>)
    ensures
        opt1 is Some ==> result == opt1,
        opt1 is None ==> result == opt2,
{
    match opt1 {
        Some(v) => Some(v),
        None => opt2,
    }
}

} // verus!
