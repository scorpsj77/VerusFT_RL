use vstd::prelude::*;

fn main() {}

verus! {

pub const PTE_PRESENT: u64 = 1 << 0;
pub const PTE_WRITE: u64 = 1 << 1;
pub const PTE_USER: u64 = 1 << 2;

pub fn is_present(pte: u64) -> (result: bool)
    ensures
        result <==> (pte & PTE_PRESENT) != 0,
{
    (pte & PTE_PRESENT) != 0
}

pub fn is_writable(pte: u64) -> (result: bool)
    ensures
        result <==> (pte & PTE_WRITE) != 0,
{
    (pte & PTE_WRITE) != 0
}

pub fn is_user_accessible(pte: u64) -> (result: bool)
    ensures
        result <==> (pte & PTE_USER) != 0,
{
    (pte & PTE_USER) != 0
}

pub fn set_present_flag(pte: u64) -> (result: u64)
    ensures
        result == pte | PTE_PRESENT,
        (result & PTE_PRESENT) != 0,
{
    pte | PTE_PRESENT
}

} // verus!
