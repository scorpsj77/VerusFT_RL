use vstd::prelude::*;
verus! {

pub struct Counter {
    pub value: u64,
}

impl Counter {
    pub open spec fn can_add(self, amount: u64) -> bool {
        self.value as int + amount as int <= u64::MAX
    }

    pub open spec fn add_result(self, amount: u64) -> u64 {
        (self.value as int + amount as int) as u64
    }
}

pub fn safe_add(a: u64, b: u64) -> (result: Option<u64>)
    ensures
        match result {
            Some(sum) => a as int + b as int <= u64::MAX && sum == a + b,
            None => a as int + b as int > u64::MAX,
        },
{
    if a <= u64::MAX - b {
        Some(a + b)
    } else {
        None
    }
}

pub fn increment_counter(counter: &mut Counter, amount: u64) -> (result: bool)
    requires
        old(counter).value as int + amount as int <= u64::MAX,
    ensures
        result,
        counter.value == old(counter).value + amount,
{
    counter.value = counter.value + amount;
    true
}

#[verifier::auto_ext_equal(assert, assert_by, ensures)]
pub proof fn lemma_addition_commutative(a: u64, b: u64)
    requires
        a as int + b as int <= u64::MAX,
    ensures
        a as int + b as int == b as int + a as int,
{
}

pub fn main() {
}

} // verus!
