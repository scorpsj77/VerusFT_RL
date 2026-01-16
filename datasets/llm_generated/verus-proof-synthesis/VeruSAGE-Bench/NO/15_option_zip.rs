use vstd::prelude::*;

fn main() {}

verus! {

pub fn zip_options(opt1: Option<u32>, opt2: Option<u64>) -> (result: Option<(u32, u64)>)
    ensures
        opt1 is Some && opt2 is Some ==> result is Some && result.unwrap() == (opt1.unwrap(), opt2.unwrap()),
        (opt1 is None || opt2 is None) ==> result is None,
{
    match (opt1, opt2) {
        (Some(a), Some(b)) => Some((a, b)),
        _ => None,
    }
}

} // verus!
