use vstd::prelude::*;
verus! {

pub struct ScaledValue {
    pub base: u64,
    pub multiplier: u64,
}

impl ScaledValue {
    pub open spec fn can_multiply(self) -> bool {
        self.base as int * self.multiplier as int <= u64::MAX
    }

    pub open spec fn product(self) -> int {
        self.base as int * self.multiplier as int
    }
}

pub fn safe_multiply(a: u64, b: u64) -> (result: Option<u64>)
    ensures
        match result {
            Some(prod) => a as int * b as int <= u64::MAX && prod as int == a as int * b as int,
            None => a as int * b as int > u64::MAX,
        },
{
    if a == 0 || b == 0 {
        Some(0)
    } else if b <= u64::MAX / a {
        Some(a * b)
    } else {
        None
    }
}

pub fn compute_scaled_value(sv: ScaledValue) -> (result: Option<u64>)
    ensures
        match result {
            Some(v) => sv.can_multiply() && v as int == sv.product(),
            None => !sv.can_multiply(),
        },
{
    safe_multiply(sv.base, sv.multiplier)
}

#[verifier::auto_ext_equal(assert, assert_by, ensures)]
pub proof fn lemma_multiplication_by_zero(a: u64)
    ensures
        a as int * 0 == 0,
{
}

pub fn main() {
}

} // verus!
