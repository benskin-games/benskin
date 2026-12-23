//! What a person may change about a run.

#[cfg(not(target_arch = "wasm32"))]
use std::time::{SystemTime, UNIX_EPOCH};
use std::{path::PathBuf, time::Duration};

use bevy::{
    prelude::*,
    window::{PresentMode, WindowResolution},
};

#[cfg(not(target_arch = "wasm32"))]
use crate::machine::COMMIT;

/// The widest and highest picture that every graphics chip can draw, in pixels.
const LARGEST: u32 = 8_192;

/// Why the command line was refused.
#[derive(Debug, thiserror::Error, PartialEq, Eq)]
pub enum OptionError {
    /// No option has this name.
    #[error(
        "unknown option {0}. The options are --refresh-limit, --slow-ms N, --seconds N, --size WxH and --out FILE"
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
    /// The size of the window, in pixels. A phone and a browser ignore it.
    pub size: UVec2,
    /// Slows the game down on purpose in each frame, to check that the report shows it.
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
            size: UVec2::new(1280, 720),
            slow_by: Duration::ZERO,
            output: None,
        }
    }
}

impl BenchOptions {
    /// Reads the command line, without the name of the program.
    ///
    /// The JSON goes to a new file in `target/bench`. A phone and a browser have no command
    /// line: they take the default options, which only write to the log.
    ///
    /// # Errors
    ///
    /// When an option is unknown, or its value is missing or of no use.
    pub fn from_args(args: impl IntoIterator<Item = String>) -> Result<Self, OptionError> {
        const SECONDS: OptionError = OptionError::Value("--seconds", "a time over 0");
        const SLOW: OptionError = OptionError::Value("--slow-ms", "a time of 0 or more");
        const OUT: OptionError = OptionError::Value("--out", "a file");
        const SIZE: OptionError = OptionError::Value("--size", "a width and a height, as 1280x720");

        let mut options = Self { output: new_file(), ..Self::default() };
        let mut args = args.into_iter();
        while let Some(arg) = args.next() {
            match arg.as_str() {
                "--refresh-limit" => options.refresh_limit = true,
                "--seconds" => {
                    let time = duration(args.next(), 1.0).filter(|time| !time.is_zero());
                    options.measured = time.ok_or(SECONDS)?;
                }
                "--slow-ms" => options.slow_by = duration(args.next(), 1_000.0).ok_or(SLOW)?,
                "--size" => options.size = size(args.next()).ok_or(SIZE)?,
                "--out" => options.output = Some(args.next().ok_or(OUT)?.into()),
                _ => return Err(OptionError::Unknown(arg)),
            }
        }
        Ok(options)
    }

    /// The window to measure in. Its pixels do not depend on the screen, so two runs draw as
    /// much.
    ///
    /// A phone and a browser ignore the size and use the whole screen or page.
    #[must_use]
    pub fn window(&self, title: &str) -> WindowPlugin {
        let present_mode =
            if self.refresh_limit { PresentMode::AutoVsync } else { PresentMode::AutoNoVsync };
        WindowPlugin {
            primary_window: Some(Window {
                title: title.into(),
                resolution: WindowResolution::from(self.size).with_scale_factor_override(1.0),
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

fn duration(value: Option<String>, units_per_second: f64) -> Option<Duration> {
    let value: f64 = value?.parse().ok()?;
    Duration::try_from_secs_f64(value / units_per_second).ok()
}

fn size(value: Option<String>) -> Option<UVec2> {
    let value = value?;
    let (width, height) = value.split_once('x')?;
    let pixels = |text: &str| text.parse().ok().filter(|pixels| (1..=LARGEST).contains(pixels));
    Some(UVec2::new(pixels(width)?, pixels(height)?))
}

/// A browser has no files, and no clock to name them with.
#[cfg(target_arch = "wasm32")]
fn new_file() -> Option<PathBuf> {
    None
}

/// A new file for each run, in a folder that git ignores.
#[cfg(not(target_arch = "wasm32"))]
fn new_file() -> Option<PathBuf> {
    let commit = COMMIT.unwrap_or("unknown");
    let short = commit.get(..12).unwrap_or(commit);
    let seconds = SystemTime::now().duration_since(UNIX_EPOCH).unwrap_or_default().as_secs();
    Some(format!("target/bench/{short}-{seconds}.json").into())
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
    fn a_report_goes_where_git_ignores_it() {
        let output = read("").unwrap().output.unwrap();
        assert!(output.starts_with("target/bench"), "{}", output.display());
    }

    #[test]
    fn the_window_waits_for_the_screen_only_when_asked() {
        let mode = |line| {
            let window = read(line).unwrap().window("test").primary_window.unwrap();
            window.present_mode
        };
        assert_eq!(mode(""), PresentMode::AutoNoVsync);
        assert_eq!(mode("--refresh-limit"), PresentMode::AutoVsync);
    }

    #[test]
    fn the_picture_has_the_size_that_was_asked() {
        assert_eq!(read("").unwrap().size, UVec2::new(1280, 720));
        assert_eq!(read("--size 320x180").unwrap().size, UVec2::new(320, 180));
    }

    #[test]
    fn a_missing_or_useless_value_is_refused() {
        for line in ["--seconds", "--seconds 0", "--seconds -3", "--seconds NaN", "--slow-ms x"] {
            assert!(matches!(read(line), Err(OptionError::Value(..))), "{line}: {:?}", read(line));
        }
        for line in ["--size", "--size 320", "--size 0x180", "--size 320x", "--size 320x99999"] {
            assert!(matches!(read(line), Err(OptionError::Value(..))), "{line}: {:?}", read(line));
        }
    }
}
