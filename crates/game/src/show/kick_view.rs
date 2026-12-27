//! What a kick looks like, and the button that asks for one. The bones of the driver's leg leave
//! their clip, bring the shoe to the animal and come back. So he kicks at any height, on foot and
//! from the seat.

use bevy::{app::AnimationSystems, prelude::*, transform::TransformSystems};

use crate::{
    bike_view::Driver,
    bindings::Action,
    foot_down::put_down,
    kick::{CanKick, Kicks},
    on_foot::OnFoot,
    on_foot_view::{BUTTON, GAP, button},
    settings_page::{KeyLetter, Page, Press, riding},
    stand_up::stand_up,
    tumble::{self, Bones, FEET, Places, Skeleton, place_of},
    walking::Model,
};

// Sizes are in logical pixels.
const ICON: f32 = 48.0;
/// The upper body, which the kick bends back.
const SPINE: &str = "mixamorig:Spine";
/// Where the arms start, in the order of [`Bones`]: the left one, then the right one.
const ARMS: [(usize, f32); 2] = [(3, 1.0), (6, -1.0)];
/// How far he leans back and spreads his arms to keep his balance, in radians.
const LEANS: f32 = 0.24;
const SPREADS: f32 = 0.55;
/// The sole stops this far before the middle of the animal, in metres.
const SHOE: f32 = 0.16;
/// A leg never stretches further than this share of its length.
const STRETCHES: f32 = 0.985;
/// Where the knee pulls the shoe on its way, from the hip: ahead, down, and out from the bike, in
/// metres.
const LIFTS: (f32, f32, f32) = (0.3, 0.42, 0.3);

/// The bones of a driver who kicks.
#[derive(Component, Debug, Clone)]
struct Leg {
    model: Entity,
    bones: Bones,
    spine: Option<Entity>,
}

/// Shows the kick.
pub struct KickViewPlugin;

impl Plugin for KickViewPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(Update, find_the_leg).add_systems(
            PostUpdate,
            // The foot that stands on the ground kicks from there.
            bend.after(AnimationSystems)
                .after(put_down)
                .after(stand_up)
                .before(TransformSystems::Propagate),
        );
    }
}

/// Shows the button. It needs `SettingsPagePlugin`, which reads the presses.
pub struct KickButtonPlugin;

impl Plugin for KickButtonPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(Startup, build_the_button).add_systems(Update, show_the_button);
    }
}

fn build_the_button(mut commands: Commands, assets: Res<AssetServer>) {
    let node = Node { width: px(ICON), height: px(ICON), ..default() };
    commands.spawn((
        button(Press::Kick, "Kick", -(BUTTON + GAP), 0.0),
        children![
            (node, ImageNode::new(assets.load("icons/kick.png"))),
            KeyLetter::on_a_button(Action::Kick, &assets),
        ],
    ));
}

/// The button is there while a kick would hit.
fn show_the_button(
    page: Option<Res<Page>>,
    can: Res<CanKick>,
    mut buttons: Query<(&Press, &mut Visibility)>,
) {
    let seen = if can.0 && riding(page) { Visibility::Inherited } else { Visibility::Hidden };
    for (_, mut look) in buttons.iter_mut().filter(|(press, _)| **press == Press::Kick) {
        look.set_if_neq(seen);
    }
}

type AnyModel = Or<(With<Model>, With<Driver>)>;
type NewKick = (With<Kicks>, Without<Leg>);

fn find_the_leg(
    mut commands: Commands,
    kickers: Query<Entity, NewKick>,
    done: Query<Entity, (With<Leg>, Without<Kicks>)>,
    children: Query<&Children>,
    models: Query<(), AnyModel>,
    names: Query<&Name>,
    skeleton: Skeleton,
) {
    for body in &kickers {
        let model = children.iter_descendants(body).find(|it| models.contains(*it));
        let Some(model) = model else { continue };
        let is_spine = |it: &Entity| names.get(*it).is_ok_and(|name| name.as_str() == SPINE);
        let spine = children.iter_descendants(model).find(is_spine);
        commands.entity(body).insert(Leg { model, bones: skeleton.of(model), spine });
    }
    for body in &done {
        commands.entity(body).remove::<Leg>();
    }
}

/// Where the knee goes when a leg from `hip` with bones of these lengths brings the foot to `to`, and
/// where the foot then is. The knee points to `front`.
fn knee(hip: Vec3, to: Vec3, bones: (f32, f32), front: Vec3) -> (Vec3, Vec3) {
    let (upper, lower) = bones;
    let way = (to - hip).normalize_or(Vec3::NEG_Y);
    let shortest = (upper - lower).abs() + 0.01;
    let far = to.distance(hip).clamp(shortest, (upper + lower) * STRETCHES);
    let along = (upper * upper - lower * lower + far * far) / (2.0 * far);
    let out = (upper * upper - along * along).max(0.0).sqrt();
    let bends = (front - way * front.dot(way)).normalize_or(way.any_orthonormal_vector());
    (hip + way * along + bends * out, hip + way * far)
}

/// The way of the shoe from where it rests over a lifted knee to where it hits.
fn on_its_way(rests: Vec3, over: Vec3, hits: Vec3, reach: f32) -> Vec3 {
    rests.lerp(over, reach).lerp(over.lerp(hits, reach), reach)
}

/// Turns a bone in the world, wherever its holder is.
fn turn(bone: Entity, by: Quat, places: &mut Places) {
    let now = place_of(bone, places).rotation;
    let holder = tumble::holder_of(bone, places).rotation;
    if let Ok((mut place, _)) = places.get_mut(bone) {
        place.rotation = (holder.inverse() * by * now).normalize();
    }
}

fn bend(kickers: Query<(Entity, &Kicks, &Leg, Has<OnFoot>)>, mut places: Places) {
    for (body, kicks, leg, stands) in &kickers {
        let Some(bones) = leg.bones.0 else { continue };
        if places.get(leg.model).is_err() {
            continue;
        }
        let reach = kicks.kick.reach();
        let body = place_of(body, &places);
        let (ahead, right) = (body.rotation * Vec3::NEG_Z, body.rotation * Vec3::X);
        let is_right = kicks.aim.x >= 0.0 || stands;
        let ankle = FEET[usize::from(is_right)];
        let [hip, joint, foot] = [ankle - 2, ankle - 1, ankle].map(|at| bones[at]);
        let at = |bone, places: &Places| place_of(bone, places).translation;
        let from = [hip, joint, foot].map(|bone| at(bone, &places));

        let hits = body.transform_point(kicks.aim);
        let hits = hits - (hits - from[0]).normalize_or(ahead) * SHOE;
        let (lift, down, out) = LIFTS;
        let outward = if is_right { right } else { -right };
        let (over, front) = if stands {
            (from[0] + ahead * lift - Vec3::Y * down, ahead + Vec3::Y * 0.4)
        } else {
            (from[0].midpoint(from[2]) + outward * out, ahead + Vec3::Y * 0.6 + outward * 0.3)
        };
        let to = on_its_way(from[2], over, hits, reach);
        let lengths = (from[0].distance(from[1]), from[1].distance(from[2]));
        // At the start and at the end, the knee is where the clip has it.
        let clip = from[1] - from[0].midpoint(from[2]);
        let front = clip.normalize_or(front).lerp(front.normalize(), reach.min(1.0));
        let (bent, end) = knee(from[0], to, lengths, front);
        let thigh = Quat::from_rotation_arc(
            (from[1] - from[0]).normalize_or(Vec3::NEG_Y),
            (bent - from[0]).normalize_or(Vec3::NEG_Y),
        );
        turn(hip, thigh, &mut places);
        let shin = Quat::from_rotation_arc(
            (thigh * (from[2] - from[1])).normalize_or(Vec3::NEG_Y),
            (end - bent).normalize_or(Vec3::NEG_Y),
        );
        turn(joint, shin, &mut places);

        // On the bike, his hands stay on the handlebar.
        if stands {
            if let Some(spine) = leg.spine {
                turn(spine, Quat::from_axis_angle(right, LEANS * reach), &mut places);
            }
            for (arm, side) in ARMS {
                turn(bones[arm], Quat::from_axis_angle(ahead, side * SPREADS * reach), &mut places);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const HIP: Vec3 = Vec3::new(0.1, 0.9, 0.0);
    const BONES: (f32, f32) = (0.42, 0.4);

    #[test]
    fn bones_keep_their_length_and_the_knee_bends_forward() {
        for to in [Vec3::new(0.1, 0.05, 0.0), Vec3::new(0.1, 0.4, -0.5), Vec3::new(0.7, 0.4, 0.3)] {
            let (knee, foot) = knee(HIP, to, BONES, Vec3::NEG_Z);
            assert!((knee.distance(HIP) - BONES.0).abs() < 1e-3);
            assert!((knee.distance(foot) - BONES.1).abs() < 1e-3);
            assert!(foot.distance(to) < 0.05, "{foot} and not {to}");
            assert!(knee.z <= HIP.midpoint(foot).z, "{knee}");
        }
    }

    #[test]
    fn a_leg_stretches_to_what_is_too_far_and_does_not_grow() {
        let (_, foot) = knee(HIP, HIP + Vec3::NEG_Z * 5.0, BONES, Vec3::Y);
        let far = foot.distance(HIP);
        assert!(far < BONES.0 + BONES.1 && far > 0.95 * (BONES.0 + BONES.1), "{far}");
    }

    #[test]
    fn the_shoe_starts_where_it_rests_and_ends_where_it_hits() {
        let (rests, over, hits) = (Vec3::ZERO, Vec3::Y, Vec3::NEG_Z);
        assert_eq!(on_its_way(rests, over, hits, 0.0), rests);
        assert_eq!(on_its_way(rests, over, hits, 1.0), hits);
        assert!(on_its_way(rests, over, hits, 0.5).y > 0.4);
    }
}
