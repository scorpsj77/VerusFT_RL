use vstd::prelude::*;

fn main() {}

verus! {

pub fn transpose_result(res: Result<Option<u32>, ()>) -> (output: Option<Result<u32, ()>>)
    ensures
        res is Ok && res.get_Ok_0() is Some ==> output is Some && output.get_Some_0() is Ok && output.get_Some_0().get_Ok_0() == res.get_Ok_0().get_Some_0(),
        res is Ok && res.get_Ok_0() is None ==> output is None,
        res is Err ==> output is Some && output.get_Some_0() is Err,
{
    match res {
        Ok(Some(v)) => Some(Ok(v)),
        Ok(None) => None,
        Err(e) => Some(Err(e)),
    }
}

} // verus!
