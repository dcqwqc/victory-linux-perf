use std::sync::{Arc, Mutex, Weak};

pub(super) struct Deferred<T>(Arc<Mutex<Vec<T>>>);

pub(super) struct Sender<T>(Weak<Mutex<Vec<T>>>);

impl<T> Default for Deferred<T> {
    fn default() -> Self {
        Self(Arc::new(Mutex::new(Vec::new())))
    }
}

impl<T> Deferred<T> {
    pub(super) fn sender(&self) -> Sender<T> {
        Sender(Arc::downgrade(&self.0))
    }

    pub(super) fn push(&self, item: T) {
        self.0.lock().unwrap_or_else(|e| e.into_inner()).push(item);
    }

    pub(super) fn take_ready(&self, ready: impl FnMut(&T) -> bool) -> Vec<T> {
        let mut items = self.0.lock().unwrap_or_else(|e| e.into_inner());
        if items.is_empty() {
            return Vec::new();
        }
        let (ready, wait) = items.drain(..).partition(ready);
        *items = wait;
        ready
    }
}

impl<T> Sender<T> {
    pub(super) fn push(&self, item: T) {
        if let Some(queue) = self.0.upgrade() {
            queue.lock().unwrap_or_else(|e| e.into_inner()).push(item);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn destroyed_heap_sender_cannot_publish_into_replacement() {
        let old = Deferred::default();
        let sender = old.sender();
        old.push(1);
        drop(old);
        let replacement = Deferred::default();
        replacement.push(2);
        sender.push(3);
        assert_eq!(replacement.take_ready(|_| true), [2]);
        assert!(sender.0.upgrade().is_none());
    }

    #[test]
    fn heap_queues_do_not_share_events() {
        let first = Deferred::default();
        let second = Deferred::default();
        first.sender().push(1);
        second.sender().push(2);
        assert_eq!(first.take_ready(|_| true), [1]);
        assert_eq!(second.take_ready(|_| true), [2]);
    }

    #[test]
    fn not_yet_finished_events_stay_queued() {
        let queue = Deferred::default();
        for fence in [3, 1, 4, 2] {
            queue.push(fence);
        }
        assert_eq!(queue.take_ready(|&f| f <= 2), [1, 2]);
        assert_eq!(queue.take_ready(|&f| f <= 3), [3]);
        assert_eq!(queue.take_ready(|&f| f <= 4), [4]);
        assert!(queue.take_ready(|_| true).is_empty());
    }

    #[test]
    fn late_callback_releases_payload_after_owner_drops() {
        let queue = Deferred::default();
        let sender = queue.sender();
        let payload = Arc::new(());
        queue.push(payload.clone());
        drop(queue);
        sender.push(payload.clone());
        assert_eq!(Arc::strong_count(&payload), 1);
    }
}
