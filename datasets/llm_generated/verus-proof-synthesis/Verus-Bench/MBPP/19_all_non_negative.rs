use vstd::prelude::*;

fn main() {
    assert!(all_non_negative(&vec![0, 1, 2, 3, 4]));
    assert!(!all_non_negative(&vec![1, -2, 3, 4, 5]));
    assert!(all_non_negative(&vec![0, 0, 0, 1]));
}

verus! {

fn all_non_negative(arr: &Vec<i32>) -> (result: bool)
    ensures
        result == (forall|i: int| 0 <= i < arr.len() ==> arr[i] >= 0),
{
    let mut index = 0;
    while index < arr.len()
        invariant
            0 <= index <= arr.len(),
            forall|k: int| 0 <= k < index ==> arr[k] >= 0,
        decreases arr.len() - index,
    {
        if arr[index] < 0 {
            return false;
        }
        index += 1;
    }
    true
}

} // verus!
