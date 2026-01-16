use vstd::prelude::*;
verus! {

pub struct Range {
    pub start: u64,
    pub end: u64,
}

impl Range {
    pub open spec fn is_valid(self) -> bool {
        self.start <= self.end
    }

    pub open spec fn length(self) -> int
        recommends
            self.is_valid(),
    {
        self.end as int - self.start as int
    }

    pub open spec fn contains(self, position: u64) -> bool
        recommends
            self.is_valid(),
    {
        self.start <= position && position < self.end
    }

    pub open spec fn overlaps(self, other: Range) -> bool
        recommends
            self.is_valid(),
            other.is_valid(),
    {
        self.start < other.end && other.start < self.end
    }
}

pub fn check_ranges_overlap(r1: Range, r2: Range) -> (result: bool)
    requires
        r1.is_valid(),
        r2.is_valid(),
    ensures
        result == r1.overlaps(r2),
{
    r1.start < r2.end && r2.start < r1.end
}

pub fn check_point_in_range(range: Range, position: u64) -> (result: bool)
    requires
        range.is_valid(),
    ensures
        result == range.contains(position),
{
    range.start <= position && position < range.end
}

pub fn get_range_length(range: Range) -> (result: u64)
    requires
        range.is_valid(),
    ensures
        result as int == range.length(),
{
    range.end - range.start
}

#[verifier::auto_ext_equal(assert, assert_by, ensures)]
pub proof fn lemma_point_in_overlapping_ranges(r1: Range, r2: Range, pos: u64)
    requires
        r1.is_valid(),
        r2.is_valid(),
        r1.contains(pos),
        r2.contains(pos),
    ensures
        r1.overlaps(r2),
{
}

pub fn main() {
}

} // verus!
