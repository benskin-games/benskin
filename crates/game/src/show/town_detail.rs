//! Better copies of what people built, for the tiers that show them: the same shape in smaller
//! triangles, which hold a softer shade, and then with more triangles where it is round.
//!
//! The game starts with the plain copies. The better ones come one by one while it runs, so nobody
//! waits for them, and a tier that never shows them never makes them.

use std::{collections::HashMap, sync::Arc};

use benskin_sim::quality::Level;
use bevy::prelude::*;

use crate::{
    finish::ModelDetail,
    flora,
    quality::{self, QualityChoice},
    soup::Soup,
    town_look::Look,
    town_view::Detail,
    work::Work,
};

/// Copies that other threads make at the same time. More would hold back the ground.
const AT_ONCE: usize = 2;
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
    fn copy(&self, look: Look, grade: Grade) -> Mesh {
        match self {
            Self::Finished(plain) => copy_of(plain, grade).mesh(),
            Self::Raw(soup) => match grade {
                Grade::Plain => soup.finished().mesh(),
                // The better copies find the shade of their own corners.
                Grade::Fine | Grade::Round => copy_of(&soup.unlit(), grade).mesh(),
            },
            Self::Grown => flora::mesh(look, detail_of(grade)),
        }
    }
}

/// The better copies that are there, and what makes the others.
#[derive(Resource)]
pub struct Better {
    plain: Vec<(Look, Arc<Source>)>,
    copies: HashMap<(Look, Grade), Handle<Mesh>>,
    making: Vec<(Look, Grade, Work<Mesh>)>,
}

impl Better {
    pub(crate) fn new(plain: impl IntoIterator<Item = (Look, Source)>) -> Self {
        let plain = plain.into_iter().map(|(look, source)| (look, Arc::new(source))).collect();
        Self { plain, copies: HashMap::new(), making: Vec::new() }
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

    /// Starts on the next copies of this grade.
    fn start(&mut self, grade: Grade) {
        for (look, plain) in &self.plain {
            if self.making.len() >= AT_ONCE {
                return;
            }
            let is_new = !self.copies.contains_key(&(*look, grade))
                && !self.making.iter().any(|it| (it.0, it.1) == (*look, grade));
            if is_new {
                let (look, plain) = (*look, plain.clone());
                let work = Work::start(move || plain.copy(look, grade));
                self.making.push((look, grade, work));
            }
        }
    }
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
pub(crate) fn copy_of(plain: &Soup, grade: Grade) -> Soup {
    match grade {
        Grade::Plain => plain.clone(),
        Grade::Fine => {
            // Round edges come first, where there is room for them.
            let soft = plain.softer().finer_within(MOST_WHEN_FINE);
            if soft.len() > MOST_WHEN_FINE { plain.finer_within(MOST_WHEN_FINE) } else { soft }
        }
        Grade::Round if plain.len() > ROUND_ALREADY => plain.clone(),
        Grade::Round => plain.softer().finer().rounder().rounder(),
    }
}

/// Makes the copies that the tier shows, and shows each one as soon as it is there.
pub(crate) fn improve(
    choice: Option<Res<QualityChoice>>,
    asked: Res<ModelDetail>,
    mut better: ResMut<Better>,
    mut meshes: ResMut<Assets<Mesh>>,
    looks: Query<&Look>,
    mut details: Query<(&Detail, &ChildOf, &mut Mesh3d)>,
) {
    let grade = Grade::of(quality::now(choice), *asked);
    // One in each frame: a browser makes it right here.
    if let Some(at) = better.making.iter().position(|(.., work)| work.is_ready()) {
        let (look, made, work) = better.making.swap_remove(at);
        let copy = meshes.add(work.finish());
        better.copies.insert((look, made), copy.clone());
        if made == grade {
            for (_, _, mut mesh) in details.iter_mut().filter(|(detail, thing, _)| {
                detail.0 == 0 && looks.get(thing.parent()) == Ok(&look)
            }) {
                mesh.0 = copy.clone();
            }
        }
    }
    if grade != Grade::Plain {
        better.start(grade);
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
        assert!(copy_of(&plain, Grade::Fine).len() > plain.len());
    }

    #[test]
    fn a_model_with_many_triangles_gets_no_more() {
        let mut plain = Soup::default();
        for at in 0..1_000 {
            let place = Transform::from_xyz(at as f32 * 9.0, 0.0, 0.0);
            plain.add(&Soup::boxed(Vec3::ZERO, Vec3::splat(4.0), [1.0; 4]), place);
        }
        assert_eq!(copy_of(&plain, Grade::Round).len(), plain.len());
    }
}
