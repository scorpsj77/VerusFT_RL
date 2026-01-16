use vstd::prelude::*;
verus! {

pub struct LargeValue {
    pub value: u128,
}

impl LargeValue {
    pub open spec fn fits_in_u64(self) -> bool {
        self.value <= u64::MAX
    }

    pub open spec fn to_u64(self) -> u64
        recommends
            self.fits_in_u64(),
    {
        self.value as u64
    }
}

pub fn try_convert_u128_to_u64(value: u128) -> (result: Option<u64>)
    ensures
        match result {
            Some(v) => value <= u64::MAX && v == value as u64,
            None => value > u64::MAX,
        },
{
    if value <= u64::MAX as u128 {
        Some(value as u64)
    } else {
        None
    }
}

pub fn convert_large_value(lv: LargeValue) -> (result: Option<u64>)
    ensures
        match result {
            Some(v) => lv.fits_in_u64() && v == lv.value as u64,
            None => !lv.fits_in_u64(),
        },
{
    try_convert_u128_to_u64(lv.value)
}

#[verifier::auto_ext_equal(assert, assert_by, ensures)]
pub proof fn lemma_u64_fits_in_u128(value: u64)
    ensures
        value as u128 <= u64::MAX as u128,
{
}

pub fn main() {
}

} // verus!
