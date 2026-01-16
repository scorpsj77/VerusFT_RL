use vstd::prelude::*;
verus! {

pub struct AlignedBuffer {
    pub offset: u64,
    pub alignment: u64,
}

impl AlignedBuffer {
    pub open spec fn is_aligned(self) -> bool
        recommends
            self.alignment > 0,
    {
        self.offset % self.alignment == 0
    }

    pub open spec fn would_be_aligned(self, new_offset: u64) -> bool
        recommends
            self.alignment > 0,
    {
        new_offset % self.alignment == 0
    }

    pub open spec fn check_alignment_value(self, value: u64) -> bool
        recommends
            self.alignment > 0,
    {
        value == self.alignment
    }
}

pub fn check_is_aligned(offset: u64, alignment: u64) -> (result: bool)
    requires
        alignment > 0,
    ensures
        result == (offset % alignment == 0),
{
    offset % alignment == 0
}

pub fn check_would_be_aligned(offset: u64, alignment: u64) -> (result: bool)
    requires
        alignment > 0,
    ensures
        result == (offset % alignment == 0),
{
    offset % alignment == 0
}

#[verifier::auto_ext_equal(assert, assert_by, ensures)]
pub proof fn lemma_aligned_offset_valid(buffer: AlignedBuffer)
    requires
        buffer.alignment > 0,
        buffer.is_aligned(),
    ensures
        buffer.offset % buffer.alignment == 0,
{
}

pub fn main() {
}

} // verus!
