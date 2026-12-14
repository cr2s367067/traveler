use std::collections::HashMap;
use std::sync::{Arc, RwLock};
use std::time::SystemTime;

use super::{PromptKey, PromptStore, SkillName};
use crate::CoreError;

#[derive(Debug, Clone)]
pub struct PromptDoc {
    pub key: PromptKey,
    pub content: Arc<str>,
    pub loaded_at: SystemTime,
}

#[derive(Debug, Clone)]
pub struct PromptSnapshot {
    pub system: PromptDoc,
    pub skills: HashMap<SkillName, PromptDoc>,
}

/// Holds every prompt in memory so tool calls never wait on disk.
pub struct PromptManager {
    store: Arc<dyn PromptStore>,
    snapshot: Arc<RwLock<PromptSnapshot>>,
}

impl PromptManager {
    /// Loads all 5 prompts. Fails on the first missing, unreadable or empty file.
    pub async fn load(store: Arc<dyn PromptStore>) -> Result<Self, CoreError> {
        let system = read_doc(store.as_ref(), PromptKey::System).await?;
        let mut skills = HashMap::new();
        for skill in SkillName::ALL {
            skills.insert(
                skill,
                read_doc(store.as_ref(), PromptKey::Skill(skill)).await?,
            );
        }
        Ok(Self {
            store,
            snapshot: Arc::new(RwLock::new(PromptSnapshot { system, skills })),
        })
    }

    /// Re-reads one prompt. On failure the last good text stays in place.
    pub async fn reload(&self, key: PromptKey) -> Result<(), CoreError> {
        let doc = match read_doc(self.store.as_ref(), key).await {
            Ok(doc) => doc,
            Err(e) => {
                tracing::warn!(error = %e, "prompt reload failed; keeping last good text");
                return Err(e);
            }
        };
        let mut snapshot = self.snapshot.write().unwrap();
        match key {
            PromptKey::System => snapshot.system = doc,
            PromptKey::Skill(skill) => {
                snapshot.skills.insert(skill, doc);
            }
        }
        tracing::info!(file = key.rel_path(), "prompt reloaded");
        Ok(())
    }

    pub fn snapshot(&self) -> PromptSnapshot {
        self.snapshot.read().unwrap().clone()
    }

    pub fn system(&self) -> Arc<str> {
        self.snapshot.read().unwrap().system.content.clone()
    }

    pub fn skill(&self, name: &str) -> Result<Arc<str>, CoreError> {
        let skill: SkillName = name.parse()?;
        // load() fills every skill, so the entry is always there.
        Ok(self.snapshot.read().unwrap().skills[&skill].content.clone())
    }
}

async fn read_doc(store: &dyn PromptStore, key: PromptKey) -> Result<PromptDoc, CoreError> {
    let text = store.read(key).await?;
    if text.trim().is_empty() {
        return Err(CoreError::PromptUnreadable {
            path: key.rel_path().into(),
            source: std::io::Error::other("file is empty"),
        });
    }
    Ok(PromptDoc {
        key,
        content: text.into(),
        loaded_at: SystemTime::now(),
    })
}

#[cfg(test)]
pub(crate) mod tests {
    use std::sync::Mutex;

    use async_trait::async_trait;

    use super::*;

    #[derive(Default)]
    pub(crate) struct FakePromptStore {
        pub(crate) files: Mutex<HashMap<PromptKey, Result<String, String>>>,
    }

    impl FakePromptStore {
        pub(crate) fn full() -> Self {
            let fake = Self::default();
            for key in PromptKey::all() {
                fake.set(key, Ok(format!("# {}\n", key.rel_path())));
            }
            fake
        }

        pub(crate) fn set(&self, key: PromptKey, value: Result<String, String>) {
            self.files.lock().unwrap().insert(key, value);
        }
    }

    #[async_trait]
    impl PromptStore for FakePromptStore {
        async fn read(&self, key: PromptKey) -> Result<String, CoreError> {
            let path = key.rel_path().into();
            match self.files.lock().unwrap().get(&key) {
                None => Err(CoreError::PromptMissing { path }),
                Some(Ok(text)) => Ok(text.clone()),
                Some(Err(why)) => Err(CoreError::PromptUnreadable {
                    path,
                    source: std::io::Error::other(why.clone()),
                }),
            }
        }
    }

    #[tokio::test]
    async fn loads_all_five() {
        let before = SystemTime::now();
        let m = PromptManager::load(Arc::new(FakePromptStore::full()))
            .await
            .unwrap();
        let snap = m.snapshot();
        assert_eq!(snap.skills.len(), 4);
        for doc in std::iter::once(&snap.system).chain(snap.skills.values()) {
            assert!(doc.loaded_at >= before && doc.loaded_at <= SystemTime::now());
        }
        assert_eq!(&*m.system(), "# system.md\n");
        for s in SkillName::ALL {
            assert_eq!(
                &*m.skill(s.as_str()).unwrap(),
                format!("# skills/{}.md\n", s.as_str())
            );
        }
    }

    #[tokio::test]
    async fn missing_doc_names_its_path() {
        for key in PromptKey::all() {
            let fake = FakePromptStore::full();
            fake.files.lock().unwrap().remove(&key);
            match PromptManager::load(Arc::new(fake)).await {
                Err(CoreError::PromptMissing { path }) => {
                    assert_eq!(path.to_str().unwrap(), key.rel_path())
                }
                other => panic!("expected PromptMissing, got {:?}", other.err()),
            }
        }
    }

    #[tokio::test]
    async fn reload_replaces_doc() {
        let fake = Arc::new(FakePromptStore::full());
        let m = PromptManager::load(fake.clone()).await.unwrap();
        let key = PromptKey::Skill(SkillName::Review);
        let before = m.snapshot().skills[&SkillName::Review].loaded_at;
        fake.set(key, Ok("# Review v2\n".into()));
        m.reload(key).await.unwrap();
        assert_eq!(&*m.skill("review").unwrap(), "# Review v2\n");
        assert!(m.snapshot().skills[&SkillName::Review].loaded_at >= before);
    }

    #[tokio::test]
    async fn keeps_last_good_on_read_error() {
        let fake = Arc::new(FakePromptStore::full());
        let m = PromptManager::load(fake.clone()).await.unwrap();
        let old = m.system();
        fake.set(PromptKey::System, Err("disk on fire".into()));
        assert!(m.reload(PromptKey::System).await.is_err());
        assert_eq!(m.system(), old);
        fake.files.lock().unwrap().remove(&PromptKey::System);
        assert!(m.reload(PromptKey::System).await.is_err());
        fake.set(PromptKey::System, Ok("".into()));
        assert!(m.reload(PromptKey::System).await.is_err());
        assert_eq!(m.system(), old);
    }

    #[tokio::test]
    async fn unknown_skill_lists_valid() {
        let m = PromptManager::load(Arc::new(FakePromptStore::full()))
            .await
            .unwrap();
        for bad in ["bogus", "Review", "../system"] {
            match m.skill(bad) {
                Err(CoreError::UnknownSkill { name, valid }) => {
                    assert_eq!(name, bad);
                    assert_eq!(valid, SkillName::names());
                }
                other => panic!("expected UnknownSkill, got {other:?}"),
            }
        }
    }

    #[tokio::test]
    async fn empty_doc_is_unreadable() {
        let fake = FakePromptStore::full();
        fake.set(PromptKey::System, Ok("  \n".into()));
        assert!(matches!(
            PromptManager::load(Arc::new(fake)).await.err(),
            Some(CoreError::PromptUnreadable { .. })
        ));
    }
}
