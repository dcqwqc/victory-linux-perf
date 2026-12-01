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

#[cfg(test)]
mod tests {
    use super::*;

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
