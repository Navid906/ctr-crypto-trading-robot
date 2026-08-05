//! In-memory storage with persistence hooks.

use std::collections::HashMap;
use parking_lot::RwLock;

/// A storage backend for orders, trades, and positions.
pub struct Storage {
    orders: RwLock<HashMap<String, String>>,
    trades: RwLock<HashMap<String, String>>,
    positions: RwLock<HashMap<String, String>>,
}

impl Storage {
    #[must_use]
    pub fn new() -> Self {
        Self {
            orders: RwLock::new(HashMap::new()),
            trades: RwLock::new(HashMap::new()),
            positions: RwLock::new(HashMap::new()),
        }
    }
    
    /// Store an order (serialized JSON).
    pub fn store_order(&self, id: &str, data: &str) {
        self.orders.write().insert(id.to_string(), data.to_string());
    }
    
    /// Get an order by id.
    #[must_use]
    pub fn get_order(&self, id: &str) -> Option<String> {
        self.orders.read().get(id).cloned()
    }
    
    /// Store a trade (serialized JSON).
    pub fn store_trade(&self, id: &str, data: &str) {
        self.trades.write().insert(id.to_string(), data.to_string());
    }
    
    /// Store a position (serialized JSON).
    pub fn store_position(&self, id: &str, data: &str) {
        self.positions.write().insert(id.to_string(), data.to_string());
    }
    
    /// Get all stored orders.
    #[must_use]
    pub fn all_orders(&self) -> Vec<(String, String)> {
        self.orders.read().iter().map(|(k, v)| (k.clone(), v.clone())).collect()
    }
    
    /// Number of stored orders.
    #[must_use]
    pub fn order_count(&self) -> usize { self.orders.read().len() }
}

impl Default for Storage {
    fn default() -> Self { Self::new() }
}

impl std::fmt::Debug for Storage {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Storage")
            .field("orders", &self.orders.read().len())
            .field("trades", &self.trades.read().len())
            .field("positions", &self.positions.read().len())
            .finish()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    
    #[test]
    fn stores_and_retrieves() {
        let storage = Storage::new();
        storage.store_order("order-1", "{id:1}");
        assert_eq!(storage.get_order("order-1").as_deref(), Some("{id:1}"));
        assert_eq!(storage.order_count(), 1);
    }
}