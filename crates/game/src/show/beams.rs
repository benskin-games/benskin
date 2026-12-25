//! The light that the lamps of bikes and cars throw on the road.
//!
//! The ground itself draws it, in `beams.wesl`: from the true place of each glass, and along the
//! way that the lamp points. So it turns with the handlebar, leans with the bike and hangs with a
//! bent lamp. It costs a few sums for each pixel of the ground, and nothing for the rest of the
//! street.

use bevy::{asset::AssetEventSystems, prelude::*, render::render_resource::ShaderType};

use crate::{
    daylight::STREET_LAMP,
    glow::{Glow, Hue},
    lamps::{reach, share_at},
    mirror::Eye,
    quality::{self, QualityChoice},
    sky::StreetLight,
    view::Earth,
    wet::Wet,
};

mod gleams;

use gleams::{Gleam, gleams};

/// Room for this many. `beams.wesl` has it too.
pub(crate) const MOST: usize = 8;
/// How much of its light a lamp shows on the ground by day, beside its light at night.
const BY_DAY: f32 = 0.3;
/// Beyond this distance, the lamp of somebody else lights no road, in metres.
const SEEN: f32 = 90.0;
/// It lights up over this distance, in metres.
const LIGHTS_UP_OVER: f32 = 12.0;

/// A lamp that lights the road ahead of it, towards its own `-z`. Its [`Glow`] says how strong it
/// is now.
#[derive(Component, Debug, Clone, Copy, PartialEq)]
pub(crate) struct Throws {
    /// How bright the middle of the beam is on the road at night, beside the road by day.
    pub(crate) strength: f32,
    /// How far it lights, in metres.
    pub(crate) reach: f32,
    /// How much it spreads to each side for each metre ahead.
    pub(crate) spread: f32,
    /// Whose lamp it is.
    pub(crate) whose: Whose,
}

/// Which lamps shine first when a level has too few for all of them.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub(crate) enum Whose {
    /// The headlamp of the player.
    Player,
    /// The headlamp of somebody else.
    Other,
    /// The red lamp behind a vehicle: it lights the least.
    Behind,
}

/// One lamp, as the shader reads it.
#[derive(ShaderType, Debug, Clone, Copy, Default, PartialEq)]
pub(crate) struct Beam {
    /// The middle of the glass, then the strength.
    at: Vec4,
    /// Where it points, then its reach.
    ahead: Vec4,
    /// Its right side, then its spread.
    right: Vec4,
    /// Its colour.
    color: Vec4,
}

impl Beam {
    pub(crate) fn new(throws: &Throws, place: &GlobalTransform, hue: Hue, share: f32) -> Self {
        Self {
            at: place.translation().extend(throws.strength * share),
            ahead: place.forward().extend(throws.reach),
            right: place.right().extend(throws.spread),
            color: color(hue).to_vec4(),
        }
    }
}

#[cfg(test)]
impl Beam {
    /// How bright this lamp makes ground that faces along `normal`: the sums of `beams.wesl`.
    pub(crate) fn thrown(&self, place: Vec3, normal: Vec3) -> f32 {
        let smoothstep = |from: f32, to: f32, at: f32| {
            let share = ((at - from) / (to - from)).clamp(0.0, 1.0);
            share * share * (3.0 - 2.0 * share)
        };
        let way = place - self.at.truncate();
        let (ahead, right) = (self.ahead.truncate(), self.right.truncate());
        let along = way.dot(ahead);
        let far = way.length() / self.ahead.w;
        if along < 0.05 || far > 1.0 {
            return 0.0;
        }
        let aside = way.dot(right) / (along + 0.4) / self.right.w;
        let up = way.dot(right.cross(ahead)) / along;
        let spread = 0.6 * (-8.0 * aside * aside).exp() + 0.4 * (-1.2 * aside * aside).exp();
        let height = smoothstep(-2.0, -0.35, up) * (1.0 - smoothstep(0.1, 0.3, up));
        let to_light = (Vec3::Y * 2.9 - way).normalize();
        let shade = (normal.dot(to_light) / to_light.y.max(0.25)).clamp(0.0, 1.8);
        let light = self.at.w * spread * height * (1.0 - far * far).powi(2) * shade;
        light / (1.0 + 0.25 * light)
    }
}

/// Whiter than the glass: the red earth would turn a yellow light into a bright orange.
fn color(hue: Hue) -> LinearRgba {
    match hue {
        Hue::Warm => STREET_LAMP.mix(&Color::WHITE, 0.75).to_linear(),
        Hue::Fire => LinearRgba::rgb(1.0, 0.4, 0.12),
        Hue::Red => LinearRgba::rgb(1.0, 0.06, 0.03),
    }
}

/// All the lamps that light the road now.
#[derive(ShaderType, Debug, Clone, Copy, Default, PartialEq)]
pub(crate) struct Beams {
    all: [Beam; MOST],
    /// The lamps that only show on wet ground.
    gleams: [Gleam; MOST],
    /// How many of the first shine, then how many of the second.
    used: Vec4,
}

impl FromIterator<Beam> for Beams {
    fn from_iter<T: IntoIterator<Item = Beam>>(iter: T) -> Self {
        let mut beams = Self::default();
        for (place, beam) in beams.all.iter_mut().zip(iter) {
            *place = beam;
            beams.used.x += 1.0;
        }
        beams
    }
}

/// Lights the road.
pub(crate) struct BeamsPlugin;

impl Plugin for BeamsPlugin {
    fn build(&self, app: &mut App) {
        // After everything has its place for this frame, or the light would trail behind its lamp.
        app.add_systems(
            PostUpdate,
            throw.after(TransformSystems::Propagate).before(AssetEventSystems),
        );
    }
}

type Lamp =
    (&'static Throws, &'static Glow, &'static GlobalTransform, &'static InheritedVisibility);

type Shown = (&'static Glow, &'static GlobalTransform, &'static InheritedVisibility);

fn throw(
    light: Res<StreetLight>,
    tier: Option<Res<QualityChoice>>,
    camera: Single<&GlobalTransform, Eye>,
    (lamps, glows): (Query<Lamp>, Query<Shown>),
    earth: Res<Earth>,
    mut grounds: ResMut<Assets<Wet>>,
) {
    let at_once = quality::now(tier).settings().beams;
    let dark = BY_DAY + (1.0 - BY_DAY) * light.lamps;
    let away = |place: &GlobalTransform| place.translation().distance(camera.translation());
    let mut lit: Vec<_> = lamps
        .iter()
        .filter(|(_, glow, place, seen)| seen.get() && glow.strength > 0.0 && away(place) < SEEN)
        .collect();
    lit.sort_by(|(one, _, here, _), (other, _, there, _)| {
        one.whose.cmp(&other.whose).then(away(here).total_cmp(&away(there)))
    });
    // Those of the driver come first, then the headlamps of others, then the tail lamps. Each kind
    // fades out where the room for it ends.
    let ends = |whose: Whose| {
        let before = lit.iter().filter(|(throws, ..)| throws.whose < whose).count();
        let room = usize::from(at_once).saturating_sub(before) as u8;
        let these = lit.iter().filter(|(throws, ..)| throws.whose == whose);
        reach(these.map(|(.., place, _)| away(place)), room, SEEN)
    };
    let (others_end, tails_end) = (ends(Whose::Other), ends(Whose::Behind));
    let mut beams: Beams = lit
        .into_iter()
        .take(usize::from(at_once))
        .filter_map(|(throws, glow, place, _)| {
            let near = match throws.whose {
                Whose::Player => 1.0,
                Whose::Other => share_at(away(place), others_end, LIGHTS_UP_OVER),
                Whose::Behind => share_at(away(place), tails_end, LIGHTS_UP_OVER),
            };
            let share = near * glow.strength * dark;
            (share > 0.0).then(|| Beam::new(throws, place, glow.hue, share))
        })
        .collect();
    let shown = glows.iter().filter(|(.., seen)| seen.get()).map(|(glow, place, _)| (glow, place));
    let (all, used) = gleams(shown, &camera, at_once);
    (beams.gleams, beams.used.y) = (all, f32::from(used));
    if grounds.get(&earth.0).is_some_and(|ground| ground.extension.beams != beams)
        && let Some(mut ground) = grounds.get_mut(&earth.0)
    {
        ground.extension.beams = beams;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const LAMP: Throws = Throws { strength: 1.0, reach: 40.0, spread: 0.5, whose: Whose::Player };

    /// The light of a lamp at the height of a headlamp on flat ground, at this place beside and
    /// ahead of it.
    fn on_the_road(turned: Quat, (aside, ahead): (f32, f32)) -> f32 {
        let place = Transform::from_xyz(0.0, 0.9, 0.0).with_rotation(turned);
        let beam = Beam::new(&LAMP, &place.into(), Hue::Warm, 1.0);
        beam.thrown(Vec3::new(aside, 0.0, -ahead), Vec3::Y)
    }

    #[test]
    fn the_light_starts_at_the_lamp_and_lies_in_the_middle_of_its_way() {
        for ahead in [2.0, 5.0, 10.0, 20.0] {
            let middle = on_the_road(Quat::IDENTITY, (0.0, ahead));
            let beside = [-1.0, 1.0].map(|side| on_the_road(Quat::IDENTITY, (side * ahead, ahead)));
            assert!(middle > 0.3, "{ahead} m ahead: {middle}");
            assert!(beside[0] < 0.4 * middle, "{ahead} m ahead: {beside:?} beside {middle}");
            assert!((beside[0] - beside[1]).abs() < 1e-5);
        }
        assert_eq!(on_the_road(Quat::IDENTITY, (0.0, -2.0)), 0.0, "behind the bike");
        assert_eq!(on_the_road(Quat::IDENTITY, (0.0, 41.0)), 0.0, "beyond its reach");
    }

    #[test]
    fn the_light_turns_with_the_lamp() {
        let left = Quat::from_rotation_y(0.4);
        let (ahead, aside) = (10.0 * 0.4_f32.cos(), -10.0 * 0.4_f32.sin());
        let straight = on_the_road(Quat::IDENTITY, (0.0, 10.0));
        assert!((on_the_road(left, (aside, ahead)) - straight).abs() < 1e-4);
        assert!(on_the_road(left, (0.0, 10.0)) < 0.8 * straight);
    }

    #[test]
    fn a_lamp_that_hangs_down_lights_only_the_road_close_to_it() {
        let hangs = Quat::from_rotation_x(-0.6);
        assert!(on_the_road(hangs, (0.0, 1.5)) > 0.3);
        assert!(on_the_road(hangs, (0.0, 12.0)) < 0.05);
    }
}
