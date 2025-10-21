use std::sync::Arc;
use tokio::time::Duration;

use crate::batching::{batch_config::BatchConfig, batch_map::AsyncBatchMap};

#[async_trait::async_trait]
pub trait ProduceBatch<T: Send + 'static>: Send + Sync + 'static {
    type Result: Send + 'static;
    async fn produce_batch(&self, id: &str, batch: Vec<T>) -> Self::Result;
}

pub struct AsyncBatchProducer<T: Send + 'static, P: ProduceBatch<T>> {
    inner_producer: Arc<P>,
    state: Arc<AsyncBatchMap<T>>,
    config: BatchConfig,
}

impl<T: Send + 'static, P: ProduceBatch<T> + Send + Sync + 'static> AsyncBatchProducer<T, P> {
    pub fn new(inner_producer: Arc<P>, config: Option<BatchConfig>) -> Self {
        Self {
            state: Arc::new(AsyncBatchMap::new()),
            inner_producer,
            config: config.unwrap_or_default(),
        }
    }

    pub fn spawn(self: Arc<Self>) {
        match self.config {
            BatchConfig::Single(config) => tokio::spawn(async move {
                let flush_interval = Duration::from_millis(self.config.flush_interval_ms);
                let mut flush_timer = tokio::time::interval(flush_interval);

                loop {
                    flush_timer.tick().await;
                    self.flush_all().await;
                }
            }),
        };

        todo!()
    }

    pub async fn enqueue(&self, id: &str, record: T) {
        let _batch_size = todo!()
        self.state.push(id, record).await;

        self.state.push(id, record)
    }

    pub async fn flush_all(&self) {
        todo!()
    }
}
