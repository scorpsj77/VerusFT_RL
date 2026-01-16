use vstd::prelude::*;

fn main() {}

verus! {

pub fn result_ok_or(res: Result<u32, ()>, default: u32) -> (value: u32)
    ensures
        res is Ok ==> value == res.get_Ok_0(),
        res is Err ==> value == default,
{
    match res {
        Ok(v) => v,
        Err(_) => default,
    }
}

} // verus!
