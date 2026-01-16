use vstd::prelude::*;

fn main() {
    assert!(is_descending(&vec![10, 9, 8, 7, 6]));
    assert!(!is_descending(&vec![1, 2, 3, 4, 5]));
    assert!(is_descending(&vec![5, 4, 3, 2, 1]));
}

verus! {

fn is_descending(arr: &Vec<i32>) -> (result: bool)
    requires
        arr.len() > 0,
    ensures
        result == (forall|i: int, j: int| 0 <= i < j < arr.len() ==> arr[i] >= arr[j]),
{
    let mut index = 0;
    while index < arr.len() - 1
        invariant
            0 <= index <= arr.len() - 1,
            forall|k: int, l: int| 0 <= k < l <= index ==> arr[k] >= arr[l],
        decreases arr.len() - index,
    {
        if arr[index] < arr[index + 1] {
            return false;
        }
        index += 1;
    }
    true
}

} // verus!
