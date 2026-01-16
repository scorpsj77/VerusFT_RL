use vstd::prelude::*;

fn main() {}

verus! {

pub fn flatten_result(res: Result<Result<u32, ()>, ()>) -> (output: Result<u32, ()>)
    ensures
        res is Ok && res.get_Ok_0() is Ok ==> output is Ok && output.get_Ok_0() == res.get_Ok_0().get_Ok_0(),
        (res is Err || res.get_Ok_0() is Err) ==> output is Err,
{
    match res {
        Ok(Ok(v)) => Ok(v),
        Ok(Err(e)) => Err(e),
        Err(e) => Err(e),
    }
}

} // verus!
