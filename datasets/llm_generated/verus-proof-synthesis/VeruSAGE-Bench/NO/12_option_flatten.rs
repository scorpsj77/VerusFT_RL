use vstd::prelude::*;

fn main() {}

verus! {

pub fn flatten_option(opt: Option<Option<u32>>) -> (result: Option<u32>)
    ensures
        opt is Some && opt.unwrap() is Some ==> result is Some && result.unwrap() == opt.unwrap().unwrap(),
        (opt is None || opt.unwrap() is None) ==> result is None,
{
    match opt {
        Some(inner) => match inner {
            Some(v) => Some(v),
            None => None,
        },
        None => None,
    }
}

} // verus!
