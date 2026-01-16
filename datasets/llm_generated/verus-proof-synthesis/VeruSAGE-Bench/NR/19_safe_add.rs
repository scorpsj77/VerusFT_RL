use vstd::prelude::*;

fn main() {}

verus! {

pub fn safe_add_u64(a: u64, b: u64) -> (result: Result<u64, ()>)
    ensures
        a as nat + b as nat <= u64::MAX ==> result is Ok && result.unwrap() == a + b,
        a as nat + b as nat > u64::MAX ==> result is Err,
{
    if a > u64::MAX - b {
        Err(())
    } else {
        Ok(a + b)
    }
}

} // verus!
