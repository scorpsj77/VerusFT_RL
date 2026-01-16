use vstd::prelude::*;

fn main() {}

verus! {

pub fn option_map_double(opt: Option<u32>) -> (result: Option<u64>)
    ensures
        opt is Some ==> result is Some && result.unwrap() == 2 * opt.unwrap(),
        opt is None ==> result is None,
{
    match opt {
        Some(v) => Some(2 * (v as u64)),
        None => None,
    }
}

} // verus!
