use vstd::prelude::*;

fn main() {}

verus! {

pub fn is_some_and_positive(opt: &Option<i32>) -> (result: bool)
    ensures
        result <==> (opt is Some && opt.unwrap() > 0),
{
    match opt {
        Some(v) if *v > 0 => true,
        _ => false,
    }
}

} // verus!
