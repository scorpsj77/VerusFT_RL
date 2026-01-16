use vstd::prelude::*;

fn main() {}

verus! {

pub fn result_is_ok<T, E>(res: &Result<T, E>) -> (result: bool)
    ensures
        result <==> res is Ok,
{
    res.is_ok()
}

pub fn result_is_err<T, E>(res: &Result<T, E>) -> (result: bool)
    ensures
        result <==> res is Err,
{
    res.is_err()
}

} // verus!
