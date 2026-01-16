use vstd::prelude::*;

fn main() {}

verus! {

pub fn result_map_double(res: Result<u32, ()>) -> (output: Result<u64, ()>)
    ensures
        res is Ok ==> output is Ok && output.get_Ok_0() == 2 * res.get_Ok_0(),
        res is Err ==> output is Err,
{
    match res {
        Ok(v) => Ok(2 * (v as u64)),
        Err(e) => Err(e),
    }
}

} // verus!
