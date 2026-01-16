use vstd::prelude::*;

fn main() {
    assert!(contains_value(&vec![1, 2, 3, 4, 5], 3));
    assert!(!contains_value(&vec![1, 2, 4, 5], 3));
    assert!(contains_value(&vec![10, 20, 30], 20));
}

verus! {

fn contains_value(arr: &Vec<i32>, value: i32) -> (result: bool)
    ensures
        result == (exists|i: int| 0 <= i < arr.len() && arr[i] == value),
{
    let mut index = 0;
    while index < arr.len()
        invariant
            0 <= index <= arr.len(),
            forall|k: int| 0 <= k < index ==> arr[k] != value,
        decreases arr.len() - index,
    {
        if arr[index] == value {
            return true;
        }
        index += 1;
    }
    false
}

} // verus!
