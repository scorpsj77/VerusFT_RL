use vstd::prelude::*;

fn main() {}

verus! {

pub fn result_and_then_inc(res: Result<u32, ()>) -> (output: Result<u32, ()>)
    ensures
        res is Ok && res.get_Ok_0() < u32::MAX ==> output is Ok && output.get_Ok_0() == res.get_Ok_0() + 1,
        (res is Err || res.get_Ok_0() == u32::MAX) ==> output is Err,
{
    match res {
        Ok(v) if v < u32::MAX => Ok(v + 1),
        Ok(_) => Err(()),
        Err(e) => Err(e),
    }
}

} // verus!
