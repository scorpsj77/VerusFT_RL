use vstd::prelude::*;
fn main() {}

verus! {
fn contains(nums: Vec<i32>, target: i32) -> (result: bool)
    ensures
        result == (exists |i: int| 0 <= i < nums.len() && nums[i] == target),
{
    let mut i = 0;
    while i < nums.len()
        invariant
            0 <= i <= nums.len(),
            forall |k: int| 0 <= k < i ==> nums[k] != target,
        decreases nums.len() - i,
    {
        if nums[i] == target {
            return true;
        }
        i += 1;
    }
    false
}
}
