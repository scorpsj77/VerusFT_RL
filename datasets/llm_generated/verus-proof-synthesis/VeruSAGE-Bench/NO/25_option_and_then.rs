use vstd::prelude::*;

fn main() {}

verus! {

pub fn option_and_then_inc(opt: Option<u32>) -> (result: Option<u32>)
    ensures
        opt is Some && opt.unwrap() < u32::MAX ==> result is Some && result.unwrap() == opt.unwrap() + 1,
        (opt is None || opt.unwrap() == u32::MAX) ==> result is None,
{
    match opt {
        Some(v) if v < u32::MAX => Some(v + 1),
        _ => None,
    }
}

} // verus!
