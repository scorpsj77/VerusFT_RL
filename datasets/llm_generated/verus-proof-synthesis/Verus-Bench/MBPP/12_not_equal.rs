use vstd::prelude::*;

fn main() {
    assert!(not_equal(&vec![1, 2, 3, 4, 5], 10));
    assert!(!not_equal(&vec![1, 2, 10, 4, 5], 10));
    assert!(not_equal(&vec![0, 1, 2], 5));
}

verus! {

fn not_equal(arr: &Vec<i32>, value: i32) -> (result: bool)
    ensures
        result == (forall|i: int| 0 <= i < arr.len() ==> arr[i] != value),
{
    let mut index = 0;
    while index < arr.len()
        invariant
            0 <= index <= arr.len(),
            forall|k: int| 0 <= k < index ==> arr[k] != value,
        decreases arr.len() - index,
    {
        if arr[index] == value {
            return false;
        }
        index += 1;
    }
    true
}

} // verus!
