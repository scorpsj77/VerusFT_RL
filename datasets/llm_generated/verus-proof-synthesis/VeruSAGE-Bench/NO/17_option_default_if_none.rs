use vstd::prelude::*;

fn main() {}

verus! {

pub fn get_or_default(opt: &Option<u32>, default: u32) -> (result: u32)
    ensures
        opt is Some ==> result == opt.unwrap(),
        opt is None ==> result == default,
{
    match opt {
        Some(v) => *v,
        None => default,
    }
}

} // verus!
