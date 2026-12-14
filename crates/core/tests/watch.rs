use std::fs;
use std::sync::Arc;
use std::time::{Duration, Instant};

use traveler_core::prompts::{FsPromptStore, PromptKey, PromptManager};
use traveler_core::watch;

fn prompts_dir() -> tempfile::TempDir {
    let dir = tempfile::tempdir().unwrap();
    fs::create_dir(dir.path().join("skills")).unwrap();
    for key in PromptKey::all() {
        fs::write(
            dir.path().join(key.rel_path()),
            format!("# {}\n", key.rel_path()),
        )
        .unwrap();
    }
    dir
}

async fn wait_for(m: &PromptManager, want: &str) -> bool {
    let start = Instant::now();
    while start.elapsed() < Duration::from_secs(5) {
        if &*m.skill("review").unwrap() == want {
            return true;
        }
        tokio::time::sleep(Duration::from_millis(50)).await;
    }
    false
}

async fn check_reload(poll: bool) {
    let dir = prompts_dir();
    let m = Arc::new(
        PromptManager::load(Arc::new(FsPromptStore::new(dir.path())))
            .await
            .unwrap(),
    );
    let _guard = watch::spawn(dir.path().into(), m.clone(), poll).unwrap();
    tokio::time::sleep(Duration::from_millis(200)).await;

    let review = dir.path().join("skills/review.md");
    fs::write(&review, "# Review v2\n").unwrap();
    assert!(
        wait_for(&m, "# Review v2\n").await,
        "edit not seen within 5s"
    );

    // A failed read keeps the last good text.
    fs::remove_file(&review).unwrap();
    tokio::time::sleep(Duration::from_secs(3)).await;
    assert_eq!(&*m.skill("review").unwrap(), "# Review v2\n");
}

#[tokio::test]
async fn reload_within_5s() {
    check_reload(false).await;
}

#[tokio::test]
async fn reload_within_5s_polling() {
    check_reload(true).await;
}
