use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};

#[derive(Default)]
pub(super) struct Ready(AtomicBool);

impl Ready {
    pub(super) fn get(&self) -> bool {
        self.0.load(Ordering::Acquire)
    }

    pub(super) fn set(&self, valid: bool) {
        self.0.store(valid, Ordering::Release);
    }

    pub(super) fn claim(&self, uploaded: &AtomicBool, dirty: &AtomicBool) -> Option<bool> {
        if !self.get() { return None; }
        claim(uploaded, dirty)
    }
}

pub(super) fn claim(uploaded: &AtomicBool, dirty: &AtomicBool) -> Option<bool> {
    let was_uploaded = uploaded.swap(true, Ordering::AcqRel);
    let was_dirty = dirty.swap(false, Ordering::AcqRel);
    (!was_uploaded || was_dirty).then_some(!was_uploaded)
}

pub(super) fn full_read(got: usize, expected: usize) -> bool {
    expected != 0 && got == expected
}

pub(super) fn usable_read(got: usize, bytes: &[u8], initialized: bool) -> bool {
    full_read(got, bytes.len()) || (got > 0 && got < bytes.len() && (!initialized || bytes.iter().any(|&b| b != 0)))
}

pub(crate) struct UploadStamp(AtomicU64);

impl Default for UploadStamp {
    fn default() -> Self {
        Self(AtomicU64::new(u64::MAX))
    }
}

impl UploadStamp {
    pub(crate) fn submitted(&self, submission: u64) {
        assert!(submission != 0 && submission != u64::MAX);
        self.0.store(submission, Ordering::Release);
    }

    pub(crate) fn ahead_completed(&self) {
        self.0.store(0, Ordering::Release);
    }

    pub(crate) fn completed(&self, finished: u64) -> bool {
        let submission = self.0.load(Ordering::Acquire);
        submission != u64::MAX && submission <= finished
    }

    pub(crate) fn matches(&self, submission: u64, finished: u64) -> bool {
        submission != u64::MAX && submission <= finished && self.0.load(Ordering::Acquire) == submission
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn recorded_upload_requires_its_completed_submission() {
        let stamp = UploadStamp::default();
        assert!(!stamp.completed(500));
        stamp.submitted(12);
        assert!(!stamp.completed(11));
        assert!(stamp.completed(12));
        stamp.submitted(15);
        assert!(!stamp.completed(14));
        assert!(stamp.completed(15));
    }

    #[test]
    fn completed_ahead_copy_is_distinct_from_never_uploaded() {
        let stamp = UploadStamp::default();
        assert!(!stamp.completed(0));
        stamp.ahead_completed();
        assert!(stamp.completed(0));
        stamp.submitted(1);
        assert!(!stamp.completed(0));
        assert!(stamp.completed(1));
    }

    #[test]
    fn new_staging_is_not_initialized() {
        let ready = Ready::default();
        assert!(!ready.get());
        ready.set(true);
        assert!(ready.get());
    }

    #[test]
    fn failed_refresh_invalidates_staging_until_rebuilt() {
        let ready = Ready::default();
        ready.set(true);
        ready.set(false);
        assert!(!ready.get());
        ready.set(true);
        assert!(ready.get());
    }

    #[test]
    fn rejected_claim_preserves_pending_upload() {
        let ready = Ready::default();
        let uploaded = AtomicBool::new(false);
        let dirty = AtomicBool::new(true);
        assert_eq!(ready.claim(&uploaded, &dirty), None);
        assert!(!uploaded.load(Ordering::Acquire));
        assert!(dirty.load(Ordering::Acquire));
        ready.set(true);
        assert_eq!(ready.claim(&uploaded, &dirty), Some(true));
        assert_eq!(ready.claim(&uploaded, &dirty), None);
        ready.set(false);
        dirty.store(true, Ordering::Release);
        assert_eq!(ready.claim(&uploaded, &dirty), None);
        assert!(dirty.load(Ordering::Acquire));
        ready.set(true);
        assert_eq!(ready.claim(&uploaded, &dirty), Some(false));
    }

    #[test]
    fn partial_zero_bytes_cannot_replace_valid_staging() {
        assert!(!usable_read(1, &[0, 0, 0, 0], true));
        assert!(!usable_read(0, &[1, 0, 0, 0], false));
        assert!(usable_read(4, &[0, 0, 0, 0], true));
        assert!(usable_read(1, &[1, 0, 0, 0], true));
        assert!(usable_read(1, &[0, 0, 0, 0], false));
    }

    #[test]
    fn hold_proof_must_match_exact_upload_submission() {
        let stamp = UploadStamp::default();
        stamp.submitted(4);
        assert!(stamp.matches(4, 4));
        stamp.submitted(5);
        assert!(!stamp.matches(4, 5));
        assert!(!stamp.matches(5, 4));
        assert!(stamp.matches(5, 5));
    }

    #[test]
    fn zero_filled_holes_are_not_full_source_evidence() {
        assert!(!full_read(0, 0));
        assert!(!full_read(0, 4096));
        assert!(!full_read(4095, 4096));
        assert!(!full_read(4097, 4096));
        assert!(full_read(4096, 4096));
    }
}
