//! Hot-reload support for configuration.
//!
//! Watches a configuration file for changes and notifies subscribers when the
//! file is modified, allowing the running system to pick up new settings
//! without a restart.

use std::path::{Path, PathBuf};
use std::sync::Arc;

use parking_lot::RwLock;
use tracing::{debug, warn};

use crate::model::AppConfig;
use crate::source::{FileSource, Source};
use crate::Result;

/// A handle that can be used to subscribe to configuration reloads.
#[derive(Debug, Clone)]
pub struct HotReloadHandle {
    inner: Arc<HotReloadInner>,
}

#[derive(Debug)]
struct HotReloadInner {
    path: PathBuf,
    current: RwLock<AppConfig>,
    subscribers: RwLock<Vec<tokio::sync::mpsc::UnboundedSender<AppConfig>>>,
}

/// A receiver for configuration reload notifications.
pub type ReloadNotifier = tokio::sync::mpsc::UnboundedReceiver<AppConfig>;

impl HotReloadHandle {
    /// Create a new hot-reload handle for the given config file.
    ///
    /// # Errors
    /// Returns an error when the initial config cannot be loaded.
    pub fn new(path: impl AsRef<Path>) -> Result<Self> {
        let path = path.as_ref().to_path_buf();
        let source = FileSource::new(path.to_string_lossy().to_string());
        let config = source.load()?;
        Ok(Self {
            inner: Arc::new(HotReloadInner {
                path,
                current: RwLock::new(config),
                subscribers: RwLock::new(Vec::new()),
            }),
        })
    }

    /// The current configuration snapshot.
    #[must_use]
    pub fn current(&self) -> AppConfig {
        self.inner.current.read().clone()
    }

    /// Subscribe to configuration reload notifications.
    ///
    /// The returned receiver yields a new [`AppConfig`] each time the file
    /// changes and is successfully reloaded.
    #[must_use]
    pub fn subscribe(&self) -> ReloadNotifier {
        let (tx, rx) = tokio::sync::mpsc::unbounded_channel();
        self.inner.subscribers.write().push(tx);
        rx
    }

    /// Reload the configuration from disk, notifying subscribers on success.
    ///
    /// # Errors
    /// Returns an error when the file cannot be reloaded. Subscribers are
    /// not notified on failure; the previous config remains in effect.
    pub fn reload(&self) -> Result<()> {
        let source = FileSource::new(self.inner.path.to_string_lossy().to_string());
        let new_config = source.load()?;
        {
            let mut current = self.inner.current.write();
            *current = new_config.clone();
        }
        let subscribers = self.inner.subscribers.read();
        for tx in subscribers.iter() {
            if tx.send(new_config.clone()).is_err() {
                debug!("config subscriber dropped; removing");
            }
        }
        Ok(())
    }

    /// Spawn a background task that watches the file and reloads on change.
    ///
    /// The task runs until the returned [`tokio::task::JoinHandle`] is
    /// aborted or the runtime shuts down.
    #[must_use]
    pub fn spawn_watcher(self) -> tokio::task::JoinHandle<()> {
        tokio::spawn(async move {
            let path = self.inner.path.clone();
            let mut last_modified = std::time::SystemTime::UNIX_EPOCH;
            loop {
                tokio::time::sleep(std::time::Duration::from_millis(1000)).await;
                let modified = std::fs::metadata(&path)
                    .and_then(|m| m.modified())
                    .unwrap_or(std::time::SystemTime::UNIX_EPOCH);
                if modified > last_modified {
                    last_modified = modified;
                    match self.reload() {
                        Ok(_) => debug!(path = %path.display(), "config hot-reloaded"),
                        Err(e) => warn!(path = %path.display(), error = %e, "config reload failed"),
                    }
                }
            }
        })
    }
}


#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn handle_loads_initial_config() {
        let dir = tempfile::tempdir().unwrap_or_else(|_| panic!("tempdir"));
        let path = dir.path().join("config.toml");
        std::fs::write(&path, "app_name = \"initial\"\n")
            .unwrap_or_else(|_| panic!("write"));
        let handle = HotReloadHandle::new(&path).unwrap_or_else(|_| panic!("new"));
        assert_eq!(handle.current().app_name, "initial");
    }

    #[test]
    fn reload_updates_config_and_notifies() {
        let dir = tempfile::tempdir().unwrap_or_else(|_| panic!("tempdir"));
        let path = dir.path().join("config.toml");
        std::fs::write(&path, "app_name = \"initial\"\n")
            .unwrap_or_else(|_| panic!("write"));
        let handle = HotReloadHandle::new(&path).unwrap_or_else(|_| panic!("new"));
        let mut rx = handle.subscribe();

        std::fs::write(&path, "app_name = \"updated\"\n")
            .unwrap_or_else(|_| panic!("write"));
        handle.reload().unwrap_or_else(|_| panic!("reload"));

        assert_eq!(handle.current().app_name, "updated");
        let received = rx.try_recv().unwrap_or_else(|_| panic!("recv"));
        assert_eq!(received.app_name, "updated");
    }

    #[test]
    fn reload_failure_keeps_previous_config() {
        let dir = tempfile::tempdir().unwrap_or_else(|_| panic!("tempdir"));
        let path = dir.path().join("config.toml");
        std::fs::write(&path, "app_name = \"initial\"\n")
            .unwrap_or_else(|_| panic!("write"));
        let handle = HotReloadHandle::new(&path).unwrap_or_else(|_| panic!("new"));

        std::fs::write(&path, "not [valid toml").unwrap_or_else(|_| panic!("write"));
        assert!(handle.reload().is_err());
        assert_eq!(handle.current().app_name, "initial");
    }
}