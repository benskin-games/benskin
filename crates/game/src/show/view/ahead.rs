//! The roads ahead of the player with their ruts and holes, further away than the pieces of ground
//! that the bike rides on. Without them, a road would change its look a few seconds before the bike.

use benskin_sim::quality::Level;
use bevy::{camera::visibility::VisibilityRange, light::NotShadowCaster, prelude::*};

use super::{
    Earth,
    dressing::Dressed,
    ground_mesh::{MIDDLE, NEAR, OUT_OF_SIGHT, shaped_mesh},
};
use crate::{
    ground::{Shape, Stretch},
    measured::measured,
    mirror::{Eye, not_mirrored},
    quality::QualityChoice,
    work::Work,
};

/// The work on a stretch starts this much before the camera sees its shape, in metres: 2 seconds
/// of the fastest ride.
const PREPARED: f32 = 90.0;
/// A stretch loses its shape this much further away than where it gets it, in metres.
const LINGERS: f32 = 90.0;
/// So many stretches show themselves in one frame, so that no frame is late.
const IN_A_FRAME: usize = 2;

/// Up to which distance from the camera a piece of ground shows its detail, in metres.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(super) struct Reach {
    /// All of it.
    pub(super) near: f32,
    /// Its ruts, holes and bumps.
    pub(super) shape: f32,
}

impl Reach {
    pub(super) fn of(level: Level) -> Self {
        let (near, shape) = match level {
            Level::Least | Level::Light => (NEAR, MIDDLE),
            Level::Medium => (NEAR, 80.0),
            Level::Strong => (28.0, 140.0),
            Level::Full => (35.0, 200.0),
        };
        Self { near, shape }
    }

    /// Without a level, as in most tests, the least of them.
    pub(super) fn now(choice: Option<&QualityChoice>) -> Self {
        Self::of(choice.map_or(Level::Least, |choice| choice.level()))
    }
}

/// How much detail a mesh of a piece shows.
#[derive(Component, Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Detailed {
    All,
    Shape,
    Outline,
}

impl Detailed {
    /// From how far, and up to how far, the camera sees it.
    pub(super) fn range(self, reach: Reach) -> VisibilityRange {
        let (from, until) = match self {
            Self::All => (0.0, reach.near),
            Self::Shape => (reach.near, reach.shape),
            Self::Outline => (reach.shape, OUT_OF_SIGHT),
        };
        VisibilityRange::abrupt(from, until)
    }
}

/// After the player chose another quality.
pub(super) fn see_as_far_as_the_level(
    choice: Res<QualityChoice>,
    mut looks: Query<(&Detailed, &mut VisibilityRange)>,
) {
    let reach = Reach::now(Some(&choice));
    for (detailed, mut range) in &mut looks {
        range.set_if_neq(detailed.range(reach));
    }
}

/// A stretch that the camera comes near to.
#[derive(Component)]
pub(super) enum Ahead {
    /// Another thread makes its mesh.
    Shaping(Work<Mesh>),
    /// Its mesh is there.
    Shaped(Entity),
}

/// Whether a stretch shows its shape, in its own mesh or in its pieces.
pub(super) fn has_its_shape(
    stretch: &Stretch,
    ahead: Option<&Ahead>,
    dressed: &Query<(), With<Dressed>>,
) -> bool {
    matches!(ahead, Some(Ahead::Shaped(_))) || is_dressed(stretch, dressed)
}

/// Whether the camera sees all the pieces of a stretch.
pub(super) fn is_dressed(stretch: &Stretch, dressed: &Query<(), With<Dressed>>) -> bool {
    let here = stretch.here();
    !here.is_empty() && here.iter().all(|&piece| dressed.contains(piece))
}

/// Gives each stretch near the camera one mesh with its ruts and holes, until its pieces show them.
pub(super) fn shape_the_roads_ahead(
    mut commands: Commands,
    (shape, earth, choice): (Res<Shape>, Res<Earth>, Option<Res<QualityChoice>>),
    mut meshes: ResMut<Assets<Mesh>>,
    camera: Single<&Transform, Eye>,
    mut stretches: Query<(Entity, &Stretch, Option<&mut Ahead>)>,
    dressed: Query<(), With<Dressed>>,
    mut looks: Query<&mut Visibility, With<LooksAhead>>,
) {
    let until = Reach::now(choice.as_deref()).shape;
    let Vec3 { x, z, .. } = camera.translation;
    let mut left = IN_A_FRAME;
    for (entity, stretch, ahead) in &mut stretches {
        let distance = stretch.area().distance(x, z);
        // The pieces themselves reach further than the least levels show any shape.
        let is_wanted = until > MIDDLE && distance < until + PREPARED;
        let Some(mut ahead) = ahead else {
            if is_wanted {
                let (relief, pieces) = (shape.0.within(&stretch.area()), stretch.pieces.clone());
                let middle = stretch.area().middle();
                let work = Work::start(move || measured(shaped_mesh(&relief, &pieces, middle)));
                commands.entity(entity).insert(Ahead::Shaping(work));
            }
            continue;
        };
        if until <= MIDDLE || distance > until + LINGERS {
            if let Ahead::Shaped(look) = *ahead {
                commands.entity(look).despawn();
            }
            commands.entity(entity).remove::<Ahead>();
            continue;
        }
        let is_dressed = is_dressed(stretch, &dressed);
        let shown = if is_dressed { Visibility::Hidden } else { Visibility::Inherited };
        if let Ahead::Shaped(look) = *ahead {
            if let Ok(mut visibility) = looks.get_mut(look) {
                visibility.set_if_neq(shown);
            }
            continue;
        }
        if left > 0 && matches!(&*ahead, Ahead::Shaping(work) if work.is_ready()) {
            left -= 1;
            let look = commands
                .spawn((
                    Name::new("Road ahead"),
                    LooksAhead,
                    // The pieces can be faster than this mesh.
                    shown,
                    ChildOf(entity),
                    MeshMaterial3d(earth.0.clone()),
                    NotShadowCaster,
                    not_mirrored(),
                ))
                .id();
            if let Ahead::Shaping(work) = std::mem::replace(&mut *ahead, Ahead::Shaped(look)) {
                commands.entity(look).insert(Mesh3d(meshes.add(work.finish())));
            }
        }
    }
}

/// The mesh of a stretch ahead.
#[derive(Component)]
#[require(Visibility)]
pub(super) struct LooksAhead;
