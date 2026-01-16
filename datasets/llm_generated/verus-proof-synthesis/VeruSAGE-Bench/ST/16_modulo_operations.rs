use vstd::prelude::*;
verus! {

pub struct CircularBuffer {
    pub capacity: u64,
    pub write_position: u64,
}

impl CircularBuffer {
    pub open spec fn next_position(self, advance: u64) -> u64
        recommends
            self.capacity > 0,
            advance < self.capacity,
    {
        (((self.write_position as int) + (advance as int)) % (self.capacity as int)) as u64
    }

    pub open spec fn is_valid(self) -> bool {
        self.capacity > 0 && self.write_position < self.capacity
    }
}

pub fn compute_next_position(buffer: CircularBuffer, advance: u64) -> (result: u64)
    requires
        buffer.is_valid(),
        advance < buffer.capacity,
        buffer.write_position + advance <= u64::MAX,
    ensures
        result == (((buffer.write_position as int) + (advance as int)) % (buffer.capacity as int)) as u64,
        result < buffer.capacity,
{
    (buffer.write_position + advance) % buffer.capacity
}

pub fn advance_position(buffer: &mut CircularBuffer, advance: u64)
    requires
        old(buffer).is_valid(),
        advance < old(buffer).capacity,
        old(buffer).write_position + advance <= u64::MAX,
    ensures
        buffer.capacity == old(buffer).capacity,
        buffer.write_position == (((old(buffer).write_position as int) + (advance as int)) % (old(buffer).capacity as int)) as u64,
        buffer.is_valid(),
{
    buffer.write_position = (buffer.write_position + advance) % buffer.capacity;
}

#[verifier::auto_ext_equal(assert, assert_by, ensures)]
pub proof fn lemma_modulo_less_than_divisor(value: u64, divisor: u64)
    requires
        divisor > 0,
    ensures
        value % divisor < divisor,
{
}

pub fn main() {
}

} // verus!
