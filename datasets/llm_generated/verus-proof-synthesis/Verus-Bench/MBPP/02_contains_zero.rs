use vstd::prelude::*;

fn main() {
    assert!(contains_zero(&vec![1, 0, 3, 4, 5]));
    assert!(!contains_zero(&vec![1, 2, 3, 4, 5]));
    assert!(contains_zero(&vec![0, 1, 2, 3]));
}

verus! {

fn contains_zero(arr: &Vec<i32>) -> (result: bool)
    ensures
        result == (exists|i: int| 0 <= i < arr.len() && arr[i] == 0),
{
    let mut index = 0;
    while index < arr.len()
        invariant
            0 <= index <= arr.len(),
            forall|k: int| 0 <= k < index ==> arr[k] != 0,
        decreases arr.len() - index,
    {
        if arr[index] == 0 {
            return true;
        }
        index += 1;
    }
    false
}

} // verus!
