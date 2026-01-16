use vstd::prelude::*;

fn main() {
    assert!(contains_odd(&vec![2, 4, 5, 6, 8]));
    assert!(!contains_odd(&vec![2, 4, 6, 8, 10]));
    assert!(contains_odd(&vec![1, 2, 3]));
}

verus! {

fn contains_odd(arr: &Vec<i32>) -> (result: bool)
    ensures
        result == (exists|i: int| 0 <= i < arr.len() && arr[i] % 2 != 0),
{
    let mut index = 0;
    while index < arr.len()
        invariant
            0 <= index <= arr.len(),
            forall|k: int| 0 <= k < index ==> arr[k] % 2 == 0,
        decreases arr.len() - index,
    {
        if arr[index] % 2 != 0 {
            return true;
        }
        index += 1;
    }
    false
}

} // verus!
