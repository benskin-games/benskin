//! The run itself: load, warm up, measure, report, stop.

use bevy::{math::Vec3, prelude::*};

use crate::{
    budget::{BudgetError, Budgets},
    options::BenchOptions,
    report::{QualityTier, Report},
};

/// What the report says about the scene. The scene fills it in, before or during the run.
#[derive(Resource, Debug, Clone, Default)]
pub struct Scene {
    /// A short name, in lower case.
    pub name: String,
    /// What a reader must know, such as what is missing.
    pub notes: Vec<String>,
    /// The seed, when the scene uses one.
    pub seed: Option<u64>,
    /// The quality tier, when the scene has one.
    pub quality_tier: Option<QualityTier>,
    /// A digest of the path, filled in by [`Scene::passes_through`].
    pub path: Option<u64>,
}

impl Scene {
    /// Adds a place to the digest of the path. Call it once in each fixed step.
    pub fn passes_through(&mut self, place: Vec3) {
        todo!("{place}")
    }
}

/// Holds the run back while it exists: the scene is still loading something.
#[derive(Resource, Debug, Clone, Copy, Default)]
pub struct StillLoading;

/// The report of a finished run.
#[derive(Resource, Debug, Clone)]
pub struct Finished(pub Report);

/// Measures the scene of an app, then stops the app.
#[derive(Debug, Clone)]
pub struct BenchPlugin {
    options: BenchOptions,
    budgets: Budgets,
}

impl BenchPlugin {
    /// A plugin that measures as `options` say.
    ///
    /// # Errors
    ///
    /// When the budgets page cannot be read.
    pub fn new(options: BenchOptions) -> Result<Self, BudgetError> {
        Ok(Self { options, budgets: Budgets::read()? })
    }
}

impl Plugin for BenchPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<Scene>();
        todo!("{:?} {:?}", self.options, self.budgets)
    }
}
