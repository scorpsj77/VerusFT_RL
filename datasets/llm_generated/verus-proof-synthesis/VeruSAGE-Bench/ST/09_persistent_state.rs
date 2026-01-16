use vstd::prelude::*;
verus! {

pub struct PersistentState {
    pub committed: Seq<u8>,
    pub pending: Option<Seq<u8>>,
}

impl PersistentState {
    pub open spec fn len(self) -> nat {
        self.committed.len()
    }

    pub open spec fn effective_state(self) -> Seq<u8> {
        match self.pending {
            Some(p) => p,
            None => self.committed,
        }
    }

    pub open spec fn is_committed(self) -> bool {
        self.pending.is_none()
    }

    pub open spec fn has_pending(self) -> bool {
        self.pending.is_some()
    }
}

pub open spec fn commit_pending_spec(state: PersistentState) -> PersistentState {
    PersistentState {
        committed: state.effective_state(),
        pending: None,
    }
}

pub fn has_pending_data(state: &PersistentState) -> (result: bool)
    ensures
        result == state.has_pending(),
{
    state.pending.is_some()
}

pub fn is_in_committed_state(state: &PersistentState) -> (result: bool)
    ensures
        result == state.is_committed(),
{
    state.pending.is_none()
}

#[verifier::auto_ext_equal(assert, assert_by, ensures)]
pub proof fn lemma_committed_state_stable(state: PersistentState)
    requires
        state.is_committed(),
    ensures
        state.effective_state() == state.committed,
{
}

pub fn main() {
}

} // verus!
