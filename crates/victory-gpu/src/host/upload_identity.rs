use std::collections::HashMap;
use std::sync::Arc;

pub(super) struct UploadIdentities<T>(HashMap<usize, Option<Arc<T>>>);

impl<T> Default for UploadIdentities<T> {
    fn default() -> Self {
        Self(HashMap::new())
    }
}

impl<T> UploadIdentities<T> {
    pub(super) fn remember(&mut self, resource: usize, copy: &Arc<T>) {
        self.0.entry(resource)
            .and_modify(|prior| {
                if prior.as_ref().is_some_and(|prior| !Arc::ptr_eq(prior, copy)) {
                    *prior = None;
                }
            })
            .or_insert_with(|| Some(copy.clone()));
    }

    pub(super) fn get(&self, resource: usize) -> Option<Arc<T>> {
        self.0.get(&resource)?.clone()
    }
}

struct Receipt<P> {
    valid: bool,
    recording: bool,
    proof: Option<P>,
}

pub(super) struct Prepared<P>(HashMap<u64, Receipt<P>>);

impl<P> Default for Prepared<P> {
    fn default() -> Self {
        Self(HashMap::new())
    }
}

impl<P: Copy + Eq> Prepared<P> {
    pub(super) fn note(&mut self, serial: u64, valid: bool, recording: bool, proof: Option<P>) {
        let entry = self.0.entry(serial).or_insert(Receipt { valid: true, recording: false, proof: None });
        entry.valid &= valid;
        if recording {
            entry.recording = true;
            entry.proof = None;
        } else if !entry.recording {
            if let Some(prior) = entry.proof {
                entry.valid &= proof == Some(prior);
            } else {
                entry.proof = proof;
                entry.valid &= proof.is_some();
            }
        }
    }

    pub(super) fn recorded(&mut self, serial: u64, proof: P) {
        if let Some(entry) = self.0.get_mut(&serial) {
            if entry.recording && entry.valid { entry.proof = Some(proof); }
        }
    }

    pub(super) fn receipt(&self, serial: u64) -> Option<P> {
        let entry = self.0.get(&serial)?;
        entry.valid.then_some(entry.proof).flatten()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn failed_refresh_cannot_authorize_publication_with_old_receipt() {
        let mut prepared = Prepared::default();
        assert_eq!(prepared.receipt(1), None);
        prepared.note(1, true, false, Some(10));
        assert_eq!(prepared.receipt(1), Some(10));
        prepared.note(1, false, false, Some(10));
        prepared.note(1, true, true, None);
        prepared.recorded(1, 11);
        assert_eq!(prepared.receipt(1), None);
        prepared.note(2, true, true, None);
        assert_eq!(prepared.receipt(2), None);
        prepared.recorded(2, 12);
        assert_eq!(prepared.receipt(2), Some(12));
    }

    #[test]
    fn recorded_receipt_names_the_last_actual_producer() {
        let mut prepared = Prepared::default();
        prepared.note(1, true, true, None);
        prepared.note(1, true, false, Some(7));
        assert_eq!(prepared.receipt(1), None);
        prepared.recorded(1, 8);
        prepared.recorded(1, 9);
        assert_eq!(prepared.receipt(1), Some(9));
        prepared.recorded(3, 10);
        assert_eq!(prepared.receipt(3), None);
    }

    #[test]
    fn inconsistent_clean_receipts_are_rejected() {
        let mut prepared = Prepared::default();
        prepared.note(1, true, false, Some(1));
        prepared.note(1, true, false, Some(2));
        assert_eq!(prepared.receipt(1), None);
        prepared.note(2, true, false, None);
        assert_eq!(prepared.receipt(2), None);
    }

    #[test]
    fn exact_recorded_copy_is_returned_and_held() {
        let copy = Arc::new(1);
        let mut uploads = UploadIdentities::default();
        assert!(uploads.get(1).is_none());
        uploads.remember(1, &copy);
        uploads.remember(1, &copy);
        assert!(Arc::ptr_eq(&uploads.get(1).unwrap(), &copy));
        assert_eq!(Arc::strong_count(&copy), 2);
        drop(uploads);
        assert_eq!(Arc::strong_count(&copy), 1);
    }

    #[test]
    fn reused_resource_identity_remains_ambiguous_for_recording() {
        let old = Arc::new(1);
        let new = Arc::new(1);
        let mut uploads = UploadIdentities::default();
        uploads.remember(1, &old);
        uploads.remember(1, &new);
        uploads.remember(1, &old);
        assert!(uploads.get(1).is_none());
        uploads.remember(2, &new);
        assert!(Arc::ptr_eq(&uploads.get(2).unwrap(), &new));
    }
}
