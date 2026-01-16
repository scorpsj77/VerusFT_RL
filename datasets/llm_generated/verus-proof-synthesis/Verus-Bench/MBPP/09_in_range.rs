use vstd::prelude::*;

fn main() {
    assert!(in_range(&vec![5, 6, 7, 8, 9], 5, 10));
    assert!(!in_range(&vec![1, 2, 15, 4, 5], 1, 10));
    assert!(in_range(&vec![0, 1, 2], 0, 5));
}

verus! {

fn in_range(arr: &Vec<i32>, min: i32, max: i32) -> (result: bool)
    ensures
        result == (forall|i: int| 0 <= i < arr.len() ==> (min <= #[trigger] arr[i] && arr[i] < max)),
{
    let mut index = 0;
    while index < arr.len()
        invariant
            0 <= index <= arr.len(),
            forall|k: int| 0 <= k < index ==> (min <= #[trigger] arr[k] && arr[k] < max),
        decreases arr.len() - index,
    {
        if arr[index] < min || arr[index] >= max {
            return false;
        }
        index += 1;
    }
    true
}

} // verus!
