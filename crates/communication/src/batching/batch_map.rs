use std::collections::VecDeque;

use dashmap::DashMap;
use tokio::sync::Mutex;

#[derive(Debug, Clone)]
pub enum BatchConfig {
    Single(BatchConfigOptions),
}

impl Default for BatchConfig {
    fn default() -> Self {
        BatchConfig::Single(BatchConfigOptions::default())
    }
}

#[derive(Debug, Clone)]
pub struct BatchConfigOptions {
    pub(crate) batch_size: usize,
    pub(crate) flush_interval_ms: u64,
}

impl Default for BatchConfigOptions {
    fn default() -> Self {
        Self {
            batch_size: 100,
            flush_interval_ms: 10000,
        }
    }
}

/// A map that holds batches of records for logically
/// distinct widely understood resource IDs
pub struct AsyncBatchMap<T: Send + 'static> {
    inner: DashMap<String, Mutex<VecDeque<T>>>,
}

impl<T> AsyncBatchMap<T>
where
    T: Send + 'static,
{
    pub(crate) fn new() -> Self {
        Self {
            inner: DashMap::new(),
        }
    }

    pub(crate) fn size(&self, id: &str) -> usize {
        if let Some(entry) = self.inner.get(id) {
            let queue = entry.value();
            let guard = queue.try_lock();
            if let Ok(guard) = guard {
                return guard.len();
            }
        }
        0
    }

    pub(crate) async fn push(&self, id: &str, record: T) {
        let entry = self
            .inner
            .entry(id.to_owned())
            .or_insert_with(|| tokio::sync::Mutex::new(VecDeque::new()));

        let mut queue = entry.value().lock().await;
        queue.push_back(record);
    }

    pub(crate) fn ids(&self) -> Vec<String> {
        self.inner.iter().map(|entry| entry.key().clone()).collect()
    }
}
