//! People duck in the rain when nothing is over them: they bend their back and pull their head down.
//! Whoever refuses to ride in it shakes their head at the bike that stopped.
//!
//! On the bike the clips of the brakes bend the back, so the hands stay where they hold. Here the head
//! goes down, and the back of those who stand.

use bevy::{app::AnimationSystems, prelude::*, transform::TransformSystems};

use crate::{
    bones,
    climbing_view::move_the_bones,
    drenched::{Drenched, MindsTheRain},
    driver_view::Astride,
    on_foot::OnFoot,
    riders::Waving,
    startle::react,
    walking::{Model, Shown, Standing, WAIT},
    way_home::WalksHome,
};

/// The back, the neck and the head, and how far each one goes down in the heaviest rain, in radians.
/// The back of someone who sits is bent already.
const BONES: [&str; 3] = ["Spine1", "Neck", "Head"];
const DOWN: [f32; 3] = [0.22, 0.2, 0.24];
/// How much of it someone does who only waits beside the street.
const WHILE_WAITING: f32 = 0.7;
/// A head shakes this far to each side, in radians, this fast, and this long after the bike stopped, in
/// seconds.
const SHAKES: (f32, f32) = (0.38, 9.0);
const SAYS_NO: (f32, f32) = (0.2, 2.0);

/// The bones of someone who can duck.
#[derive(Component, Debug, Clone, Copy)]
struct Ducks([Entity; 3]);

/// Shows who the rain falls on. It needs `WalkingPlugin` and `DriverViewPlugin`.
pub struct DuckPlugin;

impl Plugin for DuckPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(Update, (find_the_bones, stop_waving)).add_systems(
            PostUpdate,
            duck.after(AnimationSystems)
                .after(react)
                .before(move_the_bones)
                .before(TransformSystems::Propagate),
        );
    }
}

/// How far the back of someone on the bike is bent, as a share of the clip of the brakes.
pub(crate) fn bent_on_the_bike(drenched: Option<&Drenched>) -> f32 {
    const BENT: f32 = 0.6;
    drenched.map_or(0.0, |it| BENT * it.ducks())
}

type Person = (Entity, &'static ChildOf, Has<Astride>, Option<&'static Model>);
type APerson = Or<(Added<Astride>, Added<Shown>)>;
type InTheRain = Or<(With<Drenched>, With<Waving>, With<WalksHome>)>;

fn find_the_bones(
    mut commands: Commands,
    people: Query<Person, APerson>,
    bodies: Query<(), InTheRain>,
    children: Query<&Children>,
    names: Query<&Name>,
) {
    for (person, body, is_the_driver, model) in &people {
        let walks = model.is_some_and(|it| matches!(it, Model::Driver | Model::Passenger(_)));
        if !(is_the_driver || walks) || !bodies.contains(body.parent()) {
            continue;
        }
        let found = BONES.map(|bone| {
            children.iter_descendants(person).find(|&part| {
                let name = names.get(part).ok().and_then(|it| it.strip_prefix("mixamorig:"));
                name == Some(bone)
            })
        });
        if let [Some(back), Some(neck), Some(head)] = found {
            commands.entity(person).insert(Ducks([back, neck, head]));
        }
    }
}

/// Nobody waves at a bike that they do not want.
fn stop_waving(
    mut commands: Commands,
    waiting: Query<(&Children, Option<&MindsTheRain>), With<Waving>>,
    models: Query<Option<&Standing>, With<Model>>,
) {
    for (children, minds) in &waiting {
        let refuses = minds.is_some_and(MindsTheRain::refuses);
        for &child in children {
            match models.get(child) {
                Ok(None) if refuses => _ = commands.entity(child).insert(Standing(WAIT)),
                Ok(Some(_)) if !refuses => _ = commands.entity(child).remove::<Standing>(),
                _ => {}
            }
        }
    }
}

/// How far someone turns their head to say no, this long after the bike stopped.
fn shake(stood: f32) -> f32 {
    let (from, to) = SAYS_NO;
    if (from..to).contains(&stood) { SHAKES.0 * (SHAKES.1 * (stood - from)).sin() } else { 0.0 }
}

type Body = (Option<&'static Drenched>, Option<&'static MindsTheRain>, Has<OnFoot>, Has<WalksHome>);

fn duck(
    people: Query<(Entity, &ChildOf, &Ducks, &InheritedVisibility, &Shown)>,
    bodies: Query<Body>,
    parents: Query<&ChildOf>,
    mut places: Query<&mut Transform>,
) {
    for (person, body, ducks, visible, shown) in &people {
        let Ok((drenched, minds, is_on_foot, walks_home)) = bodies.get(body.parent()) else {
            continue;
        };
        let down = drenched.map_or(0.0, |it| it.ducks()).max(minds.map_or(0.0, |_| WHILE_WAITING));
        if down <= 0.0 || !visible.get() || shown.rests {
            continue;
        }
        let no = minds.filter(|it| it.refuses()).map_or(0.0, |it| shake(it.stood()));
        let stands = is_on_foot || walks_home || minds.is_some();
        for (at, (bone, most)) in ducks.0.into_iter().zip(DOWN).enumerate() {
            if at == 0 && !stands {
                continue;
            }
            let aside = if at == 2 { no } else { 0.0 };
            // People look towards `z` in their model.
            let turned = Quat::from_rotation_y(aside) * Quat::from_rotation_x(most * down);
            bones::turn((person, bone), &parents, &mut places, |now| turned * now);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_head_says_no_for_a_moment_and_to_both_sides() {
        assert_eq!((shake(0.0), shake(5.0)), (0.0, 0.0));
        let all: Vec<f32> = (0..200u16).map(|it| shake(f32::from(it) / 100.0)).collect();
        assert!(all.iter().any(|it| *it > 0.3) && all.iter().any(|it| *it < -0.3));
    }
}
