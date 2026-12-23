//! Desktop updates: downloaded in the background, installed the next time the game starts.
//!
//! Only builds downloaded from GitHub use this crate. Store builds leave it out.

use std::{
    thread,
    time::{Duration, Instant},
};

use velopack::{UpdateCheck, UpdateManager, VelopackApp, sources::GithubSource};

/// Where the releases are. Only `just update-test` builds a game that looks somewhere else. It is
/// chosen when the game is built, so nothing on the player's computer can point it at other files.
const RELEASES: &str = match option_env!("BENSKIN_RELEASES") {
    Some(test_releases) => test_releases,
    None => "https://github.com/benskin-games/benskin",
};
const CHECK_EVERY: Duration = Duration::from_secs(6 * 60 * 60);
const WAKE_EVERY: Duration = Duration::from_secs(60);

/// Why an update could not be prepared.
#[derive(Debug, thiserror::Error)]
pub enum UpdateError {
    /// Velopack failed: no network, no release, or a game that was not installed by it.
    #[error(transparent)]
    Velopack(#[from] velopack::Error),
}

/// Installs the update downloaded last time, if any, then looks for the next one in the background.
///
/// Call it first in `main`: the process may end here while an update is being installed.
/// A failed check never disturbs the game; it is logged and tried again later.
pub fn start() {
    VelopackApp::build().run();
    let spawned = thread::Builder::new().name("updates".into()).spawn(watch);
    if let Err(error) = spawned {
        tracing::warn!("updates are off: {error}");
    }
}

fn watch() {
    let mut last_check: Option<Instant> = None;
    loop {
        if is_due(last_check.map(|at| at.elapsed())) {
            match schedule_next() {
                Ok(true) => return,
                Ok(false) => tracing::debug!("the game is up to date"),
                Err(error) => tracing::info!("no update this time: {error}"),
            }
            last_check = Some(Instant::now());
        }
        thread::sleep(WAKE_EVERY);
    }
}

fn is_due(since_last_check: Option<Duration>) -> bool {
    since_last_check.is_none_or(|elapsed| elapsed >= CHECK_EVERY)
}

/// Downloads the next version. Velopack installs it at the next start.
///
/// `wait_exit_then_apply_updates` is not used: it gives up after 60 seconds, and people play longer.
fn schedule_next() -> Result<bool, UpdateError> {
    let wants_daily_builds = option_env!("BENSKIN_DAILY").is_some();
    let source = GithubSource::new(RELEASES, None, wants_daily_builds);
    let manager = UpdateManager::new(source, None, None)?;
    let UpdateCheck::UpdateAvailable(update) = manager.check_for_updates()? else {
        return Ok(false);
    };
    manager.download_updates(&update, None)?;
    tracing::info!("an update will be installed at the next start");
    Ok(true)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn checks_as_soon_as_the_game_starts() {
        assert!(is_due(None));
    }

    #[test]
    fn waits_between_two_checks() {
        assert!(!is_due(Some(CHECK_EVERY / 2)));
    }

    #[test]
    fn checks_again_after_the_interval() {
        assert!(is_due(Some(CHECK_EVERY)));
    }
}
