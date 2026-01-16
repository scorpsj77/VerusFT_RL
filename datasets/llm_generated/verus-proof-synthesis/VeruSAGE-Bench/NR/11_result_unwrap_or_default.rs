use vstd::prelude::*;

fn main() {}

verus! {

pub fn unwrap_or_zero(res: Result<u32, ()>) -> (value: u32)
    ensures
        res is Ok ==> value == res.get_Ok_0(),
        res is Err ==> value == 0,
{
    match res {
        Ok(v) => v,
        Err(_) => 0,
    }
}

} // verus!
