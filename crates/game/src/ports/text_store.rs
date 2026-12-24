//! Keeps one small text between two starts of the game.

use std::io;

/// Where one text is kept between starts.
pub trait TextStore: Send + Sync + 'static {
    /// The saved text, or `None` when there is none.
    fn load(&self) -> Option<String>;
    /// Saves the text for the next start.
    fn save(&self, text: &str) -> io::Result<()>;
}
