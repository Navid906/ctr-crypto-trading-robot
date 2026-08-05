//! Idempotency store for order deduplication.

use std::collections::HashMap;
use parking_lot::RwLock;
use ctr_core::{ClientOrderId, OrderId};

/// Tracks submitted orders by client order id to prevent duplicates.
pub struct IdempotencyStore {
    inner: RwLock<HashMap<String, OrderId>>,
}

impl IdempotencyStore {
    #[must_use]
    pub fn new() -> Self { Self { inner: RwLock::new(HashMap::new()) } }
    
    /// Check if a client order id has been seen before.
    #[must_use]
    pub fn contains(&self, client_id: &ClientOrderId) -> bool {
        self.inner.read().contains_key(client_id.as_str())
    }
    
    /// Insert a mapping. Returns the previous order id if any.
    pub fn insert(&self, client_id: ClientOrderId, order_id: OrderId) -> Option<OrderId> {
        self.inner.write().insert(client_id.as_str().to_string(), order_id)
    }
    
    /// Get the order id for a client order id.
    #[must_use]
    pub fn get(&self, client_id: &ClientOrderId) -> Option<OrderId> {
        self.inner.read().get(client_id.as_str()).cloned()
    }
}

impl Default for IdempotencyStore {
    fn default() -> Self { Self::new() }
}

#[cfg(test)]
mod tests {
    use super::*;
    
    #[test]
    fn dedup_works() {
        let store = IdempotencyStore::new();
        let cid = ClientOrderId::generate();
        let oid = OrderId::new();
        assert!(!store.contains(&cid));
        store.insert(cid.clone(), oid);
        assert!(store.contains(&cid));
        assert_eq!(store.get(&cid), Some(oid));
    }
}