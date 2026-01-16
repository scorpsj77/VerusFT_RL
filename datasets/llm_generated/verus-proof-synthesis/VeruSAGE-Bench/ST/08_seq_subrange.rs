use vstd::prelude::*;
verus! {

pub struct DataRegion {
    pub bytes: Seq<u8>,
}

impl DataRegion {
    pub open spec fn len(self) -> nat {
        self.bytes.len()
    }

    pub open spec fn subrange(self, start: int, end: int) -> Seq<u8>
        recommends
            0 <= start <= end <= self.len(),
    {
        self.bytes.subrange(start, end)
    }

    pub open spec fn is_valid_range(self, start: nat, end: nat) -> bool {
        start <= end && end <= self.len()
    }
}

pub open spec fn get_subregion_spec(region: DataRegion, start: int, end: int) -> DataRegion
    recommends
        0 <= start <= end <= region.len(),
{
    DataRegion { bytes: region.bytes.subrange(start, end) }
}

pub fn check_valid_range(start: u64, end: u64, len: u64) -> (result: bool)
    ensures
        result == (start <= end && end <= len),
{
    start <= end && end <= len
}

#[verifier::auto_ext_equal(assert, assert_by, ensures)]
pub proof fn lemma_subrange_length(region: DataRegion, start: int, end: int)
    requires
        0 <= start <= end <= region.len(),
    ensures
        region.subrange(start, end).len() == (end - start) as nat,
{
}

#[verifier::auto_ext_equal(assert, assert_by, ensures)]
pub proof fn lemma_full_subrange(region: DataRegion)
    ensures
        region.subrange(0, region.len() as int) == region.bytes,
{
}

pub fn main() {
}

} // verus!
