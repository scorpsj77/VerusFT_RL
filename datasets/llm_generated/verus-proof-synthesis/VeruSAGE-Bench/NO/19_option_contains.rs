use vstd::prelude::*;

fn main() {}

verus! {

pub fn option_contains(opt: &Option<u32>, value: u32) -> (result: bool)
    ensures
        result <==> (opt is Some && opt.unwrap() == value),
{
    match opt {
        Some(v) if *v == value => true,
        _ => false,
    }
}

} // verus!
