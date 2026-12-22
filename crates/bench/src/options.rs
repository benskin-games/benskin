//! What a person may change about a run.

use std::{path::PathBuf, time::Duration};

use bevy::{
    prelude::*,
    window::{PresentMode, WindowResolution},
};

/// Why the command line was refused.
#[derive(Debug, thiserror::Error, PartialEq, Eq)]
pub enum OptionError {
    /// No option has this name.
    #[error(
        "unknown option {0}. The options are --refresh-limit, --slow-ms N, --seconds N and --out FILE"
    )]
    Unknown(String),
    /// The option needs a value it did not get, or cannot use.
    #[error("{0} needs {1}")]
    Value(&'static str, &'static str),
}

/// How to measure.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BenchOptions {
    /// Time in the scene that is ignored after loading.
    pub warm_up: Duration,
    /// Time in the scene that is measured.
    pub measured: Duration,
    /// Keeps the refresh limit of the screen on. A browser always keeps it on.
    pub refresh_limit: bool,
    /// Slows each frame down on purpose, to check that the report shows it.
    pub slow_by: Duration,
    /// Where to write the JSON. The log always gets it.
    pub output: Option<PathBuf>,
}

impl Default for BenchOptions {
    fn default() -> Self {
        Self {
            warm_up: Duration::from_secs(5),
            measured: Duration::from_secs(120),
            refresh_limit: cfg!(target_arch = "wasm32"),
            slow_by: Duration::ZERO,
            output: None,
        }
    }
}

impl BenchOptions {
    /// Reads the command line, without the name of the program.
    ///
    /// # Errors
    ///
    /// When an option is unknown, or its value is missing or of no use.
    pub fn from_args(args: impl IntoIterator<Item = String>) -> Result<Self, OptionError> {
        todo!("{}", args.into_iter().count())
    }

    /// The window to measure in: always 1280 by 720 pixels, so two runs draw as much.
    ///
    /// A phone and a browser ignore the size and use the whole screen or page.
    #[must_use]
    pub fn window(&self, title: &str) -> WindowPlugin {
        let present_mode =
            if self.refresh_limit { PresentMode::AutoVsync } else { PresentMode::AutoNoVsync };
        WindowPlugin {
            primary_window: Some(Window {
                title: title.into(),
                resolution: WindowResolution::new(1280, 720).with_scale_factor_override(1.0),
                resizable: false,
                present_mode,
                canvas: Some("#game".into()),
                fit_canvas_to_parent: true,
                ..default()
            }),
            ..default()
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn read(line: &str) -> Result<BenchOptions, OptionError> {
        BenchOptions::from_args(line.split_whitespace().map(String::from))
    }

    #[test]
    fn no_option_measures_two_minutes_without_the_refresh_limit() {
        let options = read("").unwrap();
        assert_eq!((options.measured, options.refresh_limit), (Duration::from_secs(120), false));
    }

    #[test]
    fn every_option_is_read() {
        let options = read("--refresh-limit --slow-ms 2.5 --seconds 10 --out a.json").unwrap();
        let expected = BenchOptions {
            measured: Duration::from_secs(10),
            refresh_limit: true,
            slow_by: Duration::from_micros(2_500),
            output: Some("a.json".into()),
            ..BenchOptions::default()
        };
        assert_eq!(options, expected);
    }

    #[test]
    fn a_misspelt_option_is_refused() {
        assert_eq!(read("--slow 5"), Err(OptionError::Unknown("--slow".into())));
    }

    #[test]
    fn a_missing_or_useless_value_is_refused() {
        for line in ["--seconds", "--seconds 0", "--seconds -3", "--seconds NaN", "--slow-ms x"] {
            assert!(matches!(read(line), Err(OptionError::Value(..))), "{line}: {:?}", read(line));
        }
    }
}
