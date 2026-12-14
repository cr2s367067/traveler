use std::collections::HashSet;
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::time::Duration;

use notify::{Event, PollWatcher, RecursiveMode, Watcher};

use crate::prompts::{PromptKey, PromptManager};

const DEBOUNCE: Duration = Duration::from_millis(300);
const POLL_EVERY: Duration = Duration::from_secs(2);

/// Keep this alive: dropping it stops the watcher.
pub type WatchGuard = Box<dyn Watcher + Send>;

/// Watches the prompts folder and reloads changed prompt files after a 300 ms quiet period.
/// `poll` uses PollWatcher, for Docker bind mounts that miss native events.
pub fn spawn(root: PathBuf, manager: Arc<PromptManager>, poll: bool) -> notify::Result<WatchGuard> {
    let (tx, mut rx) = tokio::sync::mpsc::unbounded_channel::<Vec<PathBuf>>();
    let handler = move |res: notify::Result<Event>| {
        if let Ok(event) = res {
            let _ = tx.send(event.paths);
        }
    };
    let mut watcher: WatchGuard = if poll {
        Box::new(PollWatcher::new(
            handler,
            notify::Config::default().with_poll_interval(POLL_EVERY),
        )?)
    } else {
        Box::new(notify::recommended_watcher(handler)?)
    };
    watcher.watch(&root, RecursiveMode::Recursive)?;

    // Events may arrive with the canonical path (/private/var/... on macOS).
    let roots = [root.canonicalize().unwrap_or_else(|_| root.clone()), root];
    tokio::spawn(async move {
        while let Some(paths) = rx.recv().await {
            let mut keys: HashSet<PromptKey> = keys_for(&roots, &paths).collect();
            loop {
                match tokio::time::timeout(DEBOUNCE, rx.recv()).await {
                    Ok(Some(more)) => keys.extend(keys_for(&roots, &more)),
                    Ok(None) => return,
                    Err(_) => break,
                }
            }
            for key in keys {
                // reload() logs failures and keeps the old text.
                let _ = manager.reload(key).await;
            }
        }
    });
    Ok(watcher)
}

/// Maps event paths to the 5 known prompt files; anything else is ignored.
fn keys_for<'a>(
    roots: &'a [PathBuf],
    paths: &'a [PathBuf],
) -> impl Iterator<Item = PromptKey> + 'a {
    paths.iter().filter_map(move |path| key_for(roots, path))
}

fn key_for(roots: &[PathBuf], path: &Path) -> Option<PromptKey> {
    PromptKey::all().find(|key| roots.iter().any(|root| path == root.join(key.rel_path())))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::prompts::SkillName;

    #[test]
    fn maps_only_known_files() {
        let roots = [PathBuf::from("/p")];
        assert_eq!(
            key_for(&roots, Path::new("/p/system.md")),
            Some(PromptKey::System)
        );
        assert_eq!(
            key_for(&roots, Path::new("/p/skills/review.md")),
            Some(PromptKey::Skill(SkillName::Review))
        );
        for other in [
            "/p/skills/system.md",
            "/p/notes.md",
            "/p/skills/review.md.swp",
            "/x/system.md",
        ] {
            assert_eq!(key_for(&roots, Path::new(other)), None, "{other}");
        }
    }
}
