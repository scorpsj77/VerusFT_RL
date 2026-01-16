use vstd::prelude::*;

fn main() {}

verus! {

pub open spec fn aligned(addr: nat, size: nat) -> bool {
    addr % size == 0
}

pub fn align_up_checked(addr: u64, alignment: u64) -> (result: Result<u64, ()>)
    requires
        alignment > 0,
    ensures
        result is Ok ==> result.get_Ok_0() >= addr && aligned(result.get_Ok_0() as nat, alignment as nat),
        result is Err ==> addr as nat + alignment as nat > u64::MAX,
{
    if addr > u64::MAX - alignment + 1 {
        Err(())
    } else {
        let remainder = addr % alignment;
        if remainder == 0 {
            Ok(addr)
        } else {
            Ok(addr + (alignment - remainder))
        }
    }
}

} // verus!
