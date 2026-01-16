use vstd::prelude::*;

fn main() {}

verus! {

pub const USER_SPACE_END: u64 = 0x0000_7FFF_FFFF_FFFF;
pub const KERNEL_SPACE_START: u64 = 0xFFFF_8000_0000_0000;

pub fn is_user_address(addr: u64) -> (result: bool)
    ensures
        result <==> addr <= USER_SPACE_END,
{
    addr <= USER_SPACE_END
}

pub fn is_kernel_address(addr: u64) -> (result: bool)
    ensures
        result <==> addr >= KERNEL_SPACE_START,
{
    addr >= KERNEL_SPACE_START
}

pub fn is_valid_user_region(start: u64, size: u64) -> (result: bool)
    requires
        size > 0,
    ensures
        result <==> (start <= USER_SPACE_END && start + size - 1 <= USER_SPACE_END),
{
    start <= USER_SPACE_END &&
    start <= USER_SPACE_END - (size - 1)
}

} // verus!
