//! Gives the memory that the game no longer needs back to Linux.
//!
//! While the models load, the game takes and frees many large pieces of memory. The C library of Linux
//! learns from that to keep such pieces for later, and then holds hundreds of megabytes that nobody uses.
//! With a fixed limit it does not learn: each piece over the limit goes back at once. The library reads
//! the limit only when a program starts, so the game starts itself again, in the same process.

use std::{ffi::OsString, os::unix::process::CommandExt, process::Command};

/// The name that the C library gives to the limit.
const LIMIT: &str = "MALLOC_MMAP_THRESHOLD_";
/// In bytes. The pictures of the models are larger, and almost nothing that changes in each frame is.
const BYTES: &str = "1000000";

/// Starts the game again with the limit, unless it has one. Call it before anything else.
pub fn give_back_freed_memory() {
    let Ok(program) = std::env::current_exe() else { return };
    let set = std::env::var_os(LIMIT);
    if let Some(mut again) = again(program.into(), std::env::args_os(), set) {
        // It only comes back when it fails. The game then runs as well, with more memory.
        let error = again.exec();
        eprintln!("the game keeps the memory that it frees: {error}");
    }
}

/// The same start with the limit, or nothing when there is a limit already.
fn again(
    program: OsString,
    mut words: impl Iterator<Item = OsString>,
    set: Option<OsString>,
) -> Option<Command> {
    if set.is_some() {
        return None;
    }
    let mut again = Command::new(&program);
    again.arg0(words.next().unwrap_or(program)).args(words).env(LIMIT, BYTES);
    Some(again)
}

#[cfg(test)]
mod tests {
    use std::ffi::OsStr;

    use super::*;

    #[test]
    fn the_second_start_has_the_limit_and_the_same_words() {
        let words = ["game", "--hour", "20"].map(OsString::from);
        let again = again("/opt/game".into(), words.into_iter(), None).unwrap();
        assert_eq!(again.get_program(), "/opt/game");
        assert_eq!(again.get_args().collect::<Vec<_>>(), ["--hour", "20"]);
        let limit = (OsStr::new(LIMIT), Some(OsStr::new(BYTES)));
        assert_eq!(again.get_envs().collect::<Vec<_>>(), [limit]);
    }

    #[test]
    fn a_game_with_a_limit_does_not_start_again() {
        assert!(again("/opt/game".into(), std::iter::empty(), Some("5".into())).is_none());
    }
}
