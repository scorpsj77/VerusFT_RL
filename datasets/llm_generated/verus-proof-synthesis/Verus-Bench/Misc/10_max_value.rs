use vstd::prelude::*;
fn main() {}

verus! {
fn max_value(nums: Vec<i32>) -> (max_val: i32)
    requires
        nums.len() > 0,
    ensures
        forall |i: int| 0 <= i < nums@.len() ==> nums@[i] <= max_val,
        exists |i: int| 0 <= i < nums@.len() && nums@[i] == max_val,
{
    let mut max_val = nums[0];
    let mut i = 1;
    while i < nums.len()
        invariant
            1 <= i <= nums.len(),
            forall |k: int| 0 <= k < i ==> nums@[k] <= max_val,
            exists |k: int| 0 <= k < i && nums@[k] == max_val,
        decreases nums.len() - i,
    {
        if nums[i] > max_val {
            max_val = nums[i];
        }
        i += 1;
    }
    max_val
}
}
