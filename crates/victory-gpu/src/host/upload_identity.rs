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

#[derive(Default)]
pub(super) struct Prepared(HashMap<u64, bool>);

impl Prepared {
    pub(super) fn note(&mut self, serial: u64, valid: bool) {
        self.0.entry(serial).and_modify(|previous| *previous &= valid).or_insert(valid);
    }

    pub(super) fn permits(&self, serial: u64) -> bool {
        self.0.get(&serial) == Some(&true)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn failed_refresh_cannot_authorize_publication_with_old_receipt() {
        let mut prepared = Prepared::default();
        assert!(!prepared.permits(1));
        prepared.note(1, true);
        assert!(prepared.permits(1));
        prepared.note(1, false);
        prepared.note(1, true);
        assert!(!prepared.permits(1));
        prepared.note(2, true);
        assert!(prepared.permits(2));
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
