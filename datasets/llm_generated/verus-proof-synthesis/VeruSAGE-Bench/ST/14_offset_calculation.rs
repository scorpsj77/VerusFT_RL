use vstd::prelude::*;
verus! {

pub struct MemoryRegion {
    pub base_address: u64,
    pub size: u64,
}

impl MemoryRegion {
    pub open spec fn end_address(self) -> int {
        self.base_address as int + self.size as int
    }

    pub open spec fn contains_offset(self, offset: u64) -> bool {
        offset < self.size
    }

    pub open spec fn absolute_address(self, offset: u64) -> int
        recommends
            self.contains_offset(offset),
            self.end_address() <= u64::MAX,
    {
        self.base_address as int + offset as int
    }
}

pub fn calculate_absolute_address(region: MemoryRegion, offset: u64) -> (result: u64)
    requires
        offset < region.size,
        region.base_address as int + region.size as int <= u64::MAX,
    ensures
        result as int == region.base_address as int + offset as int,
        result >= region.base_address,
{
    region.base_address + offset
}

pub fn is_offset_valid(region: &MemoryRegion, offset: u64) -> (result: bool)
    ensures
        result == (offset < region.size),
{
    offset < region.size
}

#[verifier::auto_ext_equal(assert, assert_by, ensures)]
pub proof fn lemma_offset_in_bounds(region: MemoryRegion, offset: u64)
    requires
        region.contains_offset(offset),
        region.end_address() <= u64::MAX,
    ensures
        region.absolute_address(offset) < region.end_address(),
{
}

pub fn main() {
}

} // verus!
