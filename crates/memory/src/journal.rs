//! Trade journal.

use std::collections::VecDeque;
use parking_lot::RwLock;

/// A single journal entry.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct JournalEntry {
    pub timestamp: ctr_core::ExchangeTimestamp,
    pub message: String,
}

/// A trade journal that records events.
pub struct TradeJournal {
    entries: RwLock<VecDeque<JournalEntry>>,
    max_entries: usize,
}

impl TradeJournal {
    #[must_use]
    pub fn new(max_entries: usize) -> Self {
        Self { entries: RwLock::new(VecDeque::new()), max_entries }
    }
    
    /// Record an entry.
    pub fn record(&self, message: impl Into<String>) {
        let mut entries = self.entries.write();
        entries.push_back(JournalEntry {
            timestamp: ctr_core::ExchangeTimestamp::now(),
            message: message.into(),
        });
        while entries.len() > self.max_entries {
            entries.pop_front();
        }
    }
    
    /// Get all entries.
    #[must_use]
    pub fn entries(&self) -> Vec<JournalEntry> {
        self.entries.read().iter().cloned().collect()
    }
    
    /// Number of entries.
    #[must_use]
    pub fn len(&self) -> usize { self.entries.read().len() }
    
    /// Whether the journal is empty.
    #[must_use]
    pub fn is_empty(&self) -> bool { self.len() == 0 }
}

#[cfg(test)]
mod tests {
    use super::*;
    
    #[test]
    fn records_entries() {
        let journal = TradeJournal::new(10);
        journal.record("opened position");
        journal.record("closed position");
        assert_eq!(journal.len(), 2);
    }
    
    #[test]
    fn caps_entries() {
        let journal = TradeJournal::new(2);
        for i in 0..5 {
            journal.record(format!("event {i}"));
        }
        assert_eq!(journal.len(), 2);
    }
}