use vstd::prelude::*;

fn main() {
    assert!(is_less_than(&vec![1, 2, 3, 4, 5], 10));
    assert!(!is_less_than(&vec![1, 2, 15, 4, 5], 10));
    assert!(is_less_than(&vec![0, 1, 2], 5));
}

verus! {

fn is_less_than(arr: &Vec<i32>, number: i32) -> (result: bool)
    ensures
        result == (forall|i: int| 0 <= i < arr.len() ==> arr[i] < number),
{
    let mut index = 0;
    while index < arr.len()
        invariant
            0 <= index <= arr.len(),
            forall|k: int| 0 <= k < index ==> arr[k] < number,
        decreases arr.len() - index,
    {
        if arr[index] >= number {
            return false;
        }
        index += 1;
    }
    true
}

} // verus!
