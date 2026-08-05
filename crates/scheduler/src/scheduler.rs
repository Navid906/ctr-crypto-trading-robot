//! A simple in-memory task scheduler.

use std::collections::HashMap;
use std::time::{Duration, Instant};
use parking_lot::RwLock;

/// A scheduled task.
#[derive(Debug, Clone)]
pub struct ScheduledTask {
    pub name: String,
    pub interval: Duration,
    pub last_run: Option<Instant>,
}

/// A scheduler that tracks when tasks should run.
pub struct Scheduler {
    tasks: RwLock<HashMap<String, ScheduledTask>>,
}

impl Scheduler {
    #[must_use]
    pub fn new() -> Self {
        Self { tasks: RwLock::new(HashMap::new()) }
    }
    
    /// Register a recurring task.
    pub fn schedule(&self, name: impl Into<String>, interval: Duration) {
        self.tasks.write().insert(name.into(), ScheduledTask {
            name: String::new(),
            interval,
            last_run: None,
        });
    }
    
    /// Remove a task.
    pub fn unschedule(&self, name: &str) {
        self.tasks.write().remove(name);
    }
    
    /// Check if a task is due to run.
    #[must_use]
    pub fn is_due(&self, name: &str) -> bool {
        let tasks = self.tasks.read();
        if let Some(task) = tasks.get(name) {
            match task.last_run {
                None => true,
                Some(last) => last.elapsed() >= task.interval,
            }
        } else {
            false
        }
    }
    
    /// Mark a task as run.
    pub fn mark_run(&self, name: &str) {
        if let Some(task) = self.tasks.write().get_mut(name) {
            task.last_run = Some(Instant::now());
        }
    }
    
    /// The number of scheduled tasks.
    #[must_use]
    pub fn task_count(&self) -> usize { self.tasks.read().len() }
}

impl Default for Scheduler {
    fn default() -> Self { Self::new() }
}

#[cfg(test)]
mod tests {
    use super::*;
    
    #[test]
    fn task_is_due_immediately() {
        let scheduler = Scheduler::new();
        scheduler.schedule("rebalance", Duration::from_secs(60));
        assert!(scheduler.is_due("rebalance"));
        scheduler.mark_run("rebalance");
        assert!(!scheduler.is_due("rebalance"));
    }
    
    #[test]
    fn unknown_task_not_due() {
        let scheduler = Scheduler::new();
        assert!(!scheduler.is_due("missing"));
    }
}