use std::io::ErrorKind;
use std::path::PathBuf;

use async_trait::async_trait;

use super::PromptKey;
use crate::CoreError;

#[async_trait]
pub trait PromptStore: Send + Sync {
    async fn read(&self, key: PromptKey) -> Result<String, CoreError>;
}

/// Reads prompts as Markdown files from the prompts folder. Never touches a database.
pub struct FsPromptStore {
    root: PathBuf,
}

impl FsPromptStore {
    pub fn new(root: impl Into<PathBuf>) -> Self {
        Self { root: root.into() }
    }

    pub fn root(&self) -> &PathBuf {
        &self.root
    }
}

#[async_trait]
impl PromptStore for FsPromptStore {
    async fn read(&self, key: PromptKey) -> Result<String, CoreError> {
        let path = self.root.join(key.rel_path());
        tokio::fs::read_to_string(&path)
            .await
            .map_err(|source| match source.kind() {
                ErrorKind::NotFound => CoreError::PromptMissing { path },
                _ => CoreError::PromptUnreadable { path, source },
            })
    }
}
