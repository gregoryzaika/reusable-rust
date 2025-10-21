#[derive(Debug, Clone)]
#[non_exhaustive]
pub enum BatchConfig {
    Single(BatchConfigOptions),
}

impl Default for BatchConfig {
    fn default() -> Self {
        Self::Single(BatchConfigOptions::default())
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
