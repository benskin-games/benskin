//! Measures how fast a Bevy scene runs, on any system, in one form.
//!
//! Add [`BenchPlugin`] to an app, and describe the scene in [`Scene`]. The plugin waits until
//! the scene is loaded, ignores the first seconds, measures, writes the report to the log and
//! stops the app. It knows nothing about Benskin.
//!
//! ```no_run
//! use benskin_bench::{BenchOptions, BenchPlugin, Scene};
//! use bevy::prelude::*;
//!
//! fn main() -> Result {
//!     let options = BenchOptions::from_args(std::env::args().skip(1))?;
//!     App::new()
//!         .add_plugins(DefaultPlugins.set(options.window("A scene to measure")))
//!         .add_plugins(BenchPlugin::new(options)?)
//!         .insert_resource(Scene { name: "crossing".into(), ..default() })
//!         .run();
//!     Ok(())
//! }
//! ```

mod budget;
mod counts;
mod machine;
mod measure;
mod memory;
mod options;
mod report;
mod stats;

pub use budget::{BudgetError, Budgets, this_platform};
pub use counts::{Drawn, count_what_is_drawn};
pub use measure::{BenchPlugin, Finished, Scene, StillLoading};
pub use options::{BenchOptions, OptionError};
pub use report::{ChipKind, Graphics, NOT_MEASURED, QualityTier, Report};
pub use stats::Summary;
