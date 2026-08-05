//! Persistent strategy memory.

use std::collections::HashMap;
use parking_lot::RwLock;

/// Persistent memory for a strategy.
pub struct StrategyMemory {
    store: RwLock<HashMap<String, String>>,
}

impl StrategyMemory {
    #[must_use]
    pub fn new() -> Self {
        Self { store: RwLock::new(HashMap::new()) }
    }
    
    /// Store a memory.
    pub fn remember(&self, key: &str, value: &str) {
        self.store.write().insert(key.to_string(), value.to_string());
    }
    
    /// Recall a memory.
    #[must_use]
    pub fn recall(&self, key: &str) -> Option<String> {
        self.store.read().get(key).cloned()
    }
    
    /// Forget a memory.
    pub fn forget(&self, key: &str) {
        self.store.write().remove(key);
    }
    
    /// All memories.
    #[must_use]
    pub fn all(&self) -> Vec<(String, String)> {
        self.store.read().iter().map(|(k, v)| (k.clone(), v.clone())).collect()
    }
}

impl Default for StrategyMemory {
    fn default() -> Self { Self::new() }
}

#[cfg(test)]
mod tests {
    use super::*;
    
    #[test]
    fn remembers_and_recalls() {
        let memory = StrategyMemory::new();
        memory.remember("signal", "buy");
        assert_eq!(memory.recall("signal").as_deref(), Some("buy"));
        memory.forget("signal");
        assert!(memory.recall("signal").is_none());
    }
}