use vstd::prelude::*;

fn main() {
    assert!(all_odd(&vec![1, 3, 5, 7, 9]));
    assert!(!all_odd(&vec![1, 2, 3, 4, 5]));
    assert!(all_odd(&vec![11, 13, 15]));
}

verus! {

fn all_odd(arr: &Vec<i32>) -> (result: bool)
    ensures
        result == (forall|i: int| 0 <= i < arr.len() ==> arr[i] % 2 != 0),
{
    let mut index = 0;
    while index < arr.len()
        invariant
            0 <= index <= arr.len(),
            forall|k: int| 0 <= k < index ==> arr[k] % 2 != 0,
        decreases arr.len() - index,
    {
        if arr[index] % 2 == 0 {
            return false;
        }
        index += 1;
    }
    true
}

} // verus!
