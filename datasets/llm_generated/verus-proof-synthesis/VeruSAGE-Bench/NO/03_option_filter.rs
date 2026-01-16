use vstd::prelude::*;

fn main() {}

verus! {

pub fn option_filter_positive(opt: Option<i64>) -> (result: Option<i64>)
    ensures
        opt is Some && opt.unwrap() > 0 ==> result == opt,
        (opt is None || opt.unwrap() <= 0) ==> result is None,
{
    match opt {
        Some(v) if v > 0 => Some(v),
        _ => None,
    }
}

} // verus!
