use vstd::prelude::*;

fn main() {}

verus! {

pub fn abs_i32(x: i32) -> (result: u32)
    requires
        x != i32::MIN,
    ensures
        result as int == if x >= 0 { x as int } else { -(x as int) },
{
    if x >= 0 {
        x as u32
    } else {
        (-x) as u32
    }
}

} // verus!
