use vstd::prelude::*;
fn main() {}

verus! {
fn count_occurrences(nums: Vec<i32>, target: i32) -> (count: usize)
    ensures
        count <= nums.len(),
{
    let mut count = 0;
    let mut i = 0;
    while i < nums.len()
        invariant
            0 <= i <= nums.len(),
            count <= i,
        decreases nums.len() - i,
    {
        if nums[i] == target {
            count += 1;
        }
        i += 1;
    }
    count
}
}
