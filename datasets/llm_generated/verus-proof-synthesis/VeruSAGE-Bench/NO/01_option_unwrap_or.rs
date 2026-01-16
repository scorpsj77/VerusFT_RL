use vstd::prelude::*;

fn main() {}

verus! {

pub fn unwrap_or_default(opt: Option<u64>, default: u64) -> (result: u64)
    ensures
        opt is Some ==> result == opt.unwrap(),
        opt is None ==> result == default,
{
    match opt {
        Some(v) => v,
        None => default,
    }
}

} // verus!
