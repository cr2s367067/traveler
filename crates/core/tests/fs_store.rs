use std::fs;

use traveler_core::prompts::{FsPromptStore, PromptKey, PromptStore, SkillName};
use traveler_core::CoreError;

fn prompts_dir() -> tempfile::TempDir {
    let dir = tempfile::tempdir().unwrap();
    fs::create_dir(dir.path().join("skills")).unwrap();
    fs::write(dir.path().join("system.md"), "# Rules\n").unwrap();
    fs::write(dir.path().join("skills/review.md"), "# Review\n").unwrap();
    dir
}

#[tokio::test]
async fn reads_markdown_from_prompts_folder() {
    let dir = prompts_dir();
    let store = FsPromptStore::new(dir.path());
    assert_eq!(store.read(PromptKey::System).await.unwrap(), "# Rules\n");
    assert_eq!(
        store
            .read(PromptKey::Skill(SkillName::Review))
            .await
            .unwrap(),
        "# Review\n"
    );
}

#[tokio::test]
async fn missing_file_names_its_path() {
    let dir = prompts_dir();
    let err = FsPromptStore::new(dir.path())
        .read(PromptKey::Skill(SkillName::Discovery))
        .await
        .unwrap_err();
    match err {
        CoreError::PromptMissing { path } => assert!(path.ends_with("skills/discovery.md")),
        other => panic!("expected PromptMissing, got {other:?}"),
    }
}

#[tokio::test]
async fn invalid_utf8_is_unreadable() {
    let dir = prompts_dir();
    fs::write(dir.path().join("system.md"), [0xff, 0xfe, 0xfd]).unwrap();
    let err = FsPromptStore::new(dir.path())
        .read(PromptKey::System)
        .await
        .unwrap_err();
    assert!(matches!(err, CoreError::PromptUnreadable { .. }));
}
