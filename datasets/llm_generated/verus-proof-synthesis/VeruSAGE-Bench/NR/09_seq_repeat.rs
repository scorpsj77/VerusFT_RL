use vstd::prelude::*;

fn main() {}

verus! {

pub fn repeat_value(value: u32, count: usize) -> (result: Vec<u32>)
    ensures
        result.len() == count,
        forall|i: int| 0 <= i < count ==> result@[i] == value,
{
    let mut result = Vec::new();
    let mut i = 0;
    while i < count
        invariant
            0 <= i <= count,
            result.len() == i,
            forall|j: int| 0 <= j < i ==> result@[j] == value,
        decreases count - i,
    {
        result.push(value);
        i = i + 1;
    }
    result
}

} // verus!
