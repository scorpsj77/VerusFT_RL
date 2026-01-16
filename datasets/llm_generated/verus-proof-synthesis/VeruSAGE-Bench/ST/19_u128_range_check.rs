use vstd::prelude::*;
verus! {

pub struct ValueRange {
    pub min: u128,
    pub max: u128,
}

impl ValueRange {
    pub open spec fn is_valid(self) -> bool {
        self.min <= self.max
    }

    pub open spec fn contains(self, value: u128) -> bool
        recommends
            self.is_valid(),
    {
        self.min <= value && value <= self.max
    }

    pub open spec fn fits_in_u64(self) -> bool
        recommends
            self.is_valid(),
    {
        self.max <= u64::MAX as u128
    }
}

pub fn check_value_in_range(range: ValueRange, value: u128) -> (result: bool)
    requires
        range.is_valid(),
    ensures
        result == range.contains(value),
{
    range.min <= value && value <= range.max
}

pub fn check_range_fits_u64(range: ValueRange) -> (result: bool)
    requires
        range.is_valid(),
    ensures
        result == range.fits_in_u64(),
{
    range.max <= u64::MAX as u128
}

pub fn clamp_to_range(range: ValueRange, value: u128) -> (result: u128)
    requires
        range.is_valid(),
    ensures
        range.contains(result),
        (value < range.min) ==> result == range.min,
        (value > range.max) ==> result == range.max,
        (range.contains(value)) ==> result == value,
{
    if value < range.min {
        range.min
    } else if value > range.max {
        range.max
    } else {
        value
    }
}

#[verifier::auto_ext_equal(assert, assert_by, ensures)]
pub proof fn lemma_clamped_value_in_range(range: ValueRange, value: u128)
    requires
        range.is_valid(),
    ensures
        range.contains(
            if value < range.min {
                range.min
            } else if value > range.max {
                range.max
            } else {
                value
            },
        ),
{
}

pub fn main() {
}

} // verus!
