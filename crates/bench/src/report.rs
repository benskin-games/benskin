//! What a run found, as a table for people and as JSON to compare runs.

mod json;
mod table;

use crate::{budget::Budgets, stats::Summary};

/// Stands for every number this system could not give.
pub const NOT_MEASURED: &str = "not measured";

/// What draws the picture.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ChipKind {
    /// A graphics chip.
    Real,
    /// The processor pretends to be a graphics chip.
    Software,
    /// The system does not say, as some browsers do.
    Unknown,
}

impl ChipKind {
    fn name(self) -> &'static str {
        match self {
            Self::Real => "real",
            Self::Software => "software",
            Self::Unknown => "unknown",
        }
    }
}

/// The graphics chip and how the game talks to it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Graphics {
    /// The name the driver gives.
    pub chip: String,
    /// Whether the chip is real.
    pub kind: ChipKind,
    /// Vulkan, OpenGL, Metal and so on.
    pub api: String,
    /// The driver and its version.
    pub driver: String,
}

/// The quality tier of a run.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct QualityTier {
    /// The name of the tier.
    pub name: String,
    /// Whether the budgets for the lowest tier apply.
    pub lowest: bool,
}

/// Everything a run found.
#[derive(Debug, Clone, PartialEq)]
pub struct Report {
    /// The scene that was measured.
    pub scene: String,
    /// What a reader must know about the scene.
    pub notes: Vec<String>,
    /// The seed of the ride.
    pub seed: Option<u64>,
    /// A digest of the path. Two runs with the same digest rode the same way.
    pub path: Option<u64>,
    /// The commit that was built.
    pub commit: String,
    /// Whether the compiler optimised the build.
    pub optimised: bool,
    /// The operating system and the kind of processor.
    pub system: String,
    /// The name of the processor.
    pub processor: Option<String>,
    /// The graphics chip, when there is one.
    pub graphics: Option<Graphics>,
    /// Width and height of the picture, in pixels.
    pub resolution: Option<[u32; 2]>,
    /// Whose budgets judge the run.
    pub platform: String,
    /// The quality tier, when the scene has one.
    pub quality_tier: Option<QualityTier>,
    /// Whether the run asked to wait for the screen.
    pub refresh_limit: bool,
    /// Whether the frames kept the pace of the screen without being asked.
    pub follows_the_screen: bool,
    /// How much each frame was slowed down on purpose, in milliseconds.
    pub slowed_by_ms: f64,
    /// From the start of the program to the first complete frame, in seconds.
    pub loading_s: f64,
    /// What was ridden and ignored after loading, in seconds.
    pub warm_up_s: f64,
    /// How long the measured part lasted, in seconds.
    pub measured_s: f64,
    /// How many frames were measured.
    pub frames: usize,
    /// Frame times, in milliseconds.
    pub frame_ms: Option<Summary>,
    /// Share of frames over the limit, in percent.
    pub over_limit_percent: Option<f64>,
    /// Physics and rules, in milliseconds, over the frames that ran them.
    pub physics_ms: Option<Summary>,
    /// Triangles sent for the picture.
    pub triangles: Option<Summary>,
    /// Draw calls for meshes, shadows included.
    pub draw_calls: Option<Summary>,
    /// The most memory the program held, in megabytes.
    pub memory_mb: Option<f64>,
    /// The limits this version must hold.
    pub budgets: Budgets,
}

impl Report {
    /// Why these numbers must not be read as a result. Empty when they may.
    #[must_use]
    pub fn doubts(&self) -> Vec<String> {
        let mut doubts = Vec::new();
        match self.graphics.as_ref().map(|graphics| graphics.kind) {
            Some(ChipKind::Real) => {}
            Some(ChipKind::Software) => doubts
                .push("the graphics chip is software: the processor draws the picture".to_owned()),
            Some(ChipKind::Unknown) => {
                doubts.push("the system does not say if the graphics chip is real".to_owned());
            }
            None => doubts.push("nothing was drawn".to_owned()),
        }
        if !self.optimised {
            doubts.push("the build is not optimised".to_owned());
        }
        if self.slowed_by_ms > 0.0 {
            doubts.push(format!("each frame was slowed down by {} ms", self.slowed_by_ms));
        }
        if self.follows_the_screen {
            doubts.push(
                "the frames keep the pace of the screen: the refresh limit may still be on"
                    .to_owned(),
            );
        }
        doubts
    }

    fn tier_name(&self) -> &str {
        self.quality_tier.as_ref().map_or("none", |tier| &tier.name)
    }

    fn refresh_limit_state(&self) -> &'static str {
        match (self.refresh_limit, self.follows_the_screen) {
            (true, _) => "on",
            (false, true) => "off, but the frames keep the pace of the screen",
            (false, false) => "off",
        }
    }
}

#[cfg(test)]
mod tests;
