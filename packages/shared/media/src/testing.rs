//! An in-memory store for the use case tests.

#![allow(
    clippy::unused_async_trait_impl,
    reason = "the store port is asynchronous; the in-memory double has nothing to await"
)]

use std::collections::HashMap;
use std::sync::Mutex;

use crate::{ObjectStore, StorageError};

#[derive(Debug, Default)]
pub(crate) struct MemoryStore(Mutex<HashMap<String, Vec<u8>>>);

impl MemoryStore {
    pub(crate) fn is_empty(&self) -> bool {
        self.0.lock().expect("the store is not poisoned").is_empty()
    }
}

impl ObjectStore for MemoryStore {
    async fn put(&self, key: &str, bytes: Vec<u8>, _: &str) -> Result<(), StorageError> {
        self.0
            .lock()
            .expect("the store is not poisoned")
            .insert(key.to_owned(), bytes);
        Ok(())
    }

    async fn get(&self, key: &str) -> Result<Option<Vec<u8>>, StorageError> {
        Ok(self
            .0
            .lock()
            .expect("the store is not poisoned")
            .get(key)
            .cloned())
    }
}
