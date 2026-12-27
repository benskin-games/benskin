//! Better copies of what people built, for the tiers that show them: the same shape in smaller
//! triangles, which hold a softer shade, and then with more triangles where it is round.
//!
//! The game starts with the plain copies. The better ones come one by one while it runs, the nearest
//! first, so nobody waits for them. What stands nowhere near the player gets none yet, and neither does
//! a tier that never shows them.

use std::{collections::HashMap, sync::Arc};

use benskin_sim::quality::Level;
use bevy::prelude::*;

use crate::{
    finish::ModelDetail,
    flora,
    mirror::Eye,
    quality::{self, QualityChoice},
    roof_garden::has_an_old_roof,
    soup::Soup,
    town_look::Look,
    town_view::{Detail, Veil},
    work::{self, Steps},
};

/// The most triangles of a fine copy. Only the tall glass office would take more: 44,000, and a street
/// of the town centre shows several of them.
const MOST_WHEN_FINE: usize = 13_500;
/// A model with more triangles than this is round as it came. Four times as many would give a street
/// of factories 850,000.
const ROUND_ALREADY: usize = 9_000;

/// Which copy of a whole model shows.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub(crate) enum Grade {
    Plain,
    Fine,
    Round,
}

impl Grade {
    pub(crate) fn of(level: Level, asked: ModelDetail) -> Self {
        if asked.is_round(level) {
            Self::Round
        } else if level.is_light() {
            Self::Plain
        } else {
            Self::Fine
        }
    }
}

/// What a better copy comes from.
pub(crate) enum Source {
    /// The plain copy that the light levels show too.
    Finished(Soup),
    /// A model with more parts than its light copy. Its finish takes long, so it waits until a level
    /// needs it.
    Raw(Soup),
    /// A plant, which grows with as many leaves as the grade asks for.
    Grown,
}

impl Source {
    async fn copy(&self, look: Look, grade: Grade) -> Mesh {
        let soup = match self {
            Self::Finished(plain) => copy_of(plain, grade).await,
            Self::Raw(soup) => match grade {
                Grade::Plain => soup.finishing().await,
                // The better copies find the shade of their own corners.
                Grade::Fine | Grade::Round => copy_of(&soup.unlit().await, grade).await,
            },
            Self::Grown => return flora::mesh(look, detail_of(grade)),
        };
        if has_an_old_roof(look) { soup.weathered().mesh() } else { soup.mesh() }
    }
}

/// The better copies that are there, and what makes the others.
#[derive(Resource, Default)]
pub struct Better {
    plain: HashMap<Look, Arc<Source>>,
    copies: HashMap<(Look, Grade), Handle<Mesh>>,
    making: Vec<(Look, Grade, Steps<Mesh>)>,
}

impl Better {
    /// Takes in what the better copies of this look come from.
    pub(crate) fn know(&mut self, look: Look, source: Source) {
        self.plain.insert(look, Arc::new(source));
    }

    /// Lets go of this look and its copies.
    pub(crate) fn forget(&mut self, look: Look) {
        self.plain.remove(&look);
        self.copies.retain(|(known, _), _| *known != look);
        self.making.retain(|(known, ..)| *known != look);
    }

    /// Whether no copy is on its way.
    #[must_use]
    pub fn is_done(&self) -> bool {
        self.making.is_empty()
    }

    /// The copy of this grade, when it is there.
    pub(crate) fn copy(&self, look: Look, grade: Grade) -> Option<&Handle<Mesh>> {
        self.copies.get(&(look, grade))
    }

    /// Whether nobody has started on this copy yet.
    fn lacks(&self, look: Look, grade: Grade) -> bool {
        self.plain.contains_key(&look)
            && !self.copies.contains_key(&(look, grade))
            && !self.making.iter().any(|it| (it.0, it.1) == (look, grade))
    }

    /// Starts on the copy of the nearest of `things` that lacks one, when there is room for it. Each
    /// thing comes with its distance. Tells whether it looked and found none.
    fn start(&mut self, grade: Grade, things: impl Iterator<Item = (Look, f32)>) -> bool {
        if self.making.len() >= at_once() || self.plain.keys().all(|look| !self.lacks(*look, grade))
        {
            return false;
        }
        let next = things
            .filter(|(look, _)| self.lacks(*look, grade))
            .min_by(|(_, one), (_, other)| one.total_cmp(other));
        if let Some((look, _)) = next
            && let Some(plain) = self.plain.get(&look).cloned()
        {
            let work = async move { plain.copy(look, grade).await };
            // On the few shared threads, the far town and the ground would wait behind it.
            self.making.push((look, grade, Steps::aside(work)));
        }
        next.is_none()
    }
}

/// Frames without a search after one that found nothing to make: asking all things of a town takes long.
const REST: u8 = 15;

/// Copies in the making at the same time: a quarter of the cores, and never many.
fn at_once() -> usize {
    std::thread::available_parallelism().map_or(1, |cores| cores.get() / 4).clamp(1, 2)
}

/// How many leaves a plant of this grade has.
fn detail_of(grade: Grade) -> flora::Detail {
    match grade {
        Grade::Plain => flora::Detail::Some,
        Grade::Fine => flora::Detail::Good,
        Grade::Round => flora::Detail::Best,
    }
}

/// This model with the triangles that this grade gives it.
pub(crate) async fn copy_of(plain: &Soup, grade: Grade) -> Soup {
    match grade {
        Grade::Plain => plain.clone(),
        Grade::Fine => {
            // Round edges come first, where there is room for them.
            let soft = plain.softer().await.finer_within(MOST_WHEN_FINE).await;
            if soft.len() > MOST_WHEN_FINE {
                plain.finer_within(MOST_WHEN_FINE).await
            } else {
                soft
            }
        }
        Grade::Round if plain.len() > ROUND_ALREADY => plain.clone(),
        Grade::Round => {
            let fine = plain.softer().await.finer().await;
            work::pause().await;
            let round = fine.rounder();
            work::pause().await;
            round.rounder()
        }
    }
}

/// Makes the copies that the tier shows, and shows each one as soon as it is there.
pub(crate) fn improve(
    choice: Option<Res<QualityChoice>>,
    asked: Res<ModelDetail>,
    (mut better, mut veil): (ResMut<Better>, ResMut<Veil>),
    mut meshes: ResMut<Assets<Mesh>>,
    looks: Query<(&Look, &GlobalTransform)>,
    camera: Query<&GlobalTransform, Eye>,
    mut details: Query<(&Detail, &ChildOf, &mut Mesh3d)>,
    mut rest: Local<u8>,
) {
    let level = quality::now(choice);
    let grade = Grade::of(level, *asked);
    // One in each frame, because the graphics chip has to take it.
    let mut making = better.making.iter_mut().enumerate();
    let done = making.find_map(|(at, (.., work))| Some((at, veil.go_on(work)?)));
    if let Some((at, mesh)) = done {
        let (look, made, _) = better.making.swap_remove(at);
        let copy = meshes.add(mesh);
        better.copies.insert((look, made), copy.clone());
        if made == grade {
            for (_, _, mut mesh) in details.iter_mut().filter(|(detail, thing, _)| {
                detail.0 == 0 && looks.get(thing.parent()).is_ok_and(|(it, _)| it.on(level) == look)
            }) {
                mesh.0 = copy.clone();
            }
        }
    }
    *rest = rest.saturating_sub(1);
    if grade != Grade::Plain && *rest == 0 {
        let eye = camera.iter().next().map_or(Vec3::ZERO, GlobalTransform::translation);
        let things = looks.iter();
        let found_none = better.start(
            grade,
            things.map(|(look, at)| (look.on(level), at.translation().distance_squared(eye))),
        );
        *rest = if found_none { REST } else { 0 };
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_player_can_ask_for_more_or_less_than_the_level_gives() {
        let round = |round| ModelDetail { round: Some(round), ..default() };
        assert_eq!(Grade::of(Level::Light, ModelDetail::default()), Grade::Plain);
        assert_eq!(Grade::of(Level::Light, round(true)), Grade::Round);
        assert_eq!(Grade::of(Level::Full, round(false)), Grade::Fine);
    }

    #[test]
    fn a_better_copy_has_more_triangles() {
        let plain = Soup::boxed(Vec3::ZERO, Vec3::splat(4.0), [1.0; 4]);
        assert!(work::now(copy_of(&plain, Grade::Fine)).len() > plain.len());
    }

    #[test]
    fn a_model_with_many_triangles_gets_no_more() {
        let mut plain = Soup::default();
        for at in 0..1_000 {
            let place = Transform::from_xyz(at as f32 * 9.0, 0.0, 0.0);
            plain.add(&Soup::boxed(Vec3::ZERO, Vec3::splat(4.0), [1.0; 4]), place);
        }
        assert_eq!(work::now(copy_of(&plain, Grade::Round)).len(), plain.len());
    }
}
