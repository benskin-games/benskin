//! What stands or drives, and rocks when a bike runs into it: a car on its springs, a tree and a pole
//! on their foot. It is for the eyes only: what the bike hits stays where it is.

use benskin_sim::{crash::Obstacle, shock::Shock};
use bevy::prelude::*;

use crate::{
    cars_view::Wheel, crossing::Crosser, knock::Struck, patch::Lying, town_look::Look,
    town_view::Dressed,
};

/// How something rocks.
#[derive(Debug, Clone, Copy, PartialEq)]
struct Springs {
    /// How fast it swings, in radians per second.
    swing: f32,
    /// How fast it calms down: 1 never swings back.
    calm: f32,
    /// How fast it starts to turn for each metre per second of the hit, in radians per second.
    gives: f32,
    /// It never leans further, in radians.
    most: f32,
    /// Height around which it turns, above its own middle, in metres.
    around: f32,
}

/// A car of this weight leans about five degrees when a bike at full speed hits its side.
const CAR: Springs = Springs { swing: 9.0, calm: 0.2, gives: 0.6, most: 0.1, around: AXLES };
/// A tree or a pole trembles.
const STEM: Springs = Springs { swing: 16.0, calm: 0.1, gives: 0.05, most: 0.03, around: 0.0 };
/// A zebu takes a step aside and stands firm again. A loaded cart nearly tips over.
const HEAVY: Springs = Springs { swing: 7.0, calm: 0.35, gives: 0.35, most: 0.16, around: 0.0 };
/// A car leans less to its front and its back than to its sides.
const LENGTHWAYS: f32 = 0.4;
/// The body of a car turns around this height, in metres.
const AXLES: f32 = 0.35;
/// Slower and nearer to its place than this, it stands still again, in radians.
const RESTS: f32 = 0.0005;
/// The longest step, in seconds.
const LONGEST: f32 = 1.0 / 30.0;

/// Something that rocks now.
#[derive(Component, Debug, Clone, Copy)]
struct Rocks {
    springs: Springs,
    /// How far it leans towards its own `x` and `z`, in radians.
    lean: Vec2,
    rate: Vec2,
}

/// Where a part of it is while it stands still.
#[derive(Component, Debug, Clone, Copy)]
struct Still(Transform);

/// Lets things rock when a bike hits them.
pub struct RocksPlugin;

impl Plugin for RocksPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(Update, (start, rock).chain());
    }
}

impl Rocks {
    /// `towards` is the way it is pushed, seen from it.
    fn new(springs: Springs, speed: f32, towards: Vec2) -> Self {
        Self { springs, lean: Vec2::ZERO, rate: towards * speed * springs.gives }
    }

    fn later(&mut self, seconds: f32) {
        let Springs { swing, calm, most, .. } = self.springs;
        self.rate -= (self.lean * swing * swing + self.rate * 2.0 * calm * swing) * seconds;
        self.lean = (self.lean + self.rate * seconds).clamp_length_max(most);
    }

    fn is_over(&self) -> bool {
        self.lean.length() < RESTS && self.rate.length() < RESTS * self.springs.swing
    }

    /// How its parts move, seen from it.
    fn turns(&self) -> Transform {
        let turned = Quat::from_rotation_x(self.lean.y) * Quat::from_rotation_z(-self.lean.x);
        let around = Vec3::Y * self.springs.around;
        Transform::from_translation(around - turned * around).with_rotation(turned)
    }
}

/// A car gets its share of the speed. A tree stays, and only trembles.
fn springs_of(look: Look, shock: Shock) -> Option<(Springs, f32)> {
    match look {
        Look::Vehicle(_) => Some((CAR, shock.given())),
        Look::Object(_) | Look::Tree(_) | Look::Lamp => Some((STEM, shock.closing)),
        _ => None,
    }
}

type Hittable = (&'static Look, &'static GlobalTransform);
type Animal = (&'static Crosser, &'static GlobalTransform);

fn start(
    mut commands: Commands,
    mut struck: MessageReader<Struck>,
    things: Query<Hittable, With<Dressed>>,
    crossers: Query<Animal>,
) {
    for hit in struck.read() {
        let thing = things.get(hit.entity).ok();
        let thing = thing.and_then(|it| Some((springs_of(*it.0, hit.shock)?, it.1)));
        let animal = crossers.get(hit.entity).ok().map(|(crosser, place)| {
            let around = -crosser.who.size()[1] / 2.0;
            ((Springs { around, ..HEAVY }, hit.shock.given()), place)
        });
        let Some(((springs, speed), place)) = thing.or(animal) else { continue };
        let mut towards = (place.rotation().inverse() * hit.away).xz();
        if hit.shock.obstacle == Obstacle::Vehicle {
            towards.y *= LENGTHWAYS;
        }
        commands.entity(hit.entity).insert(Rocks::new(springs, speed, towards));
    }
}

/// The wheels and the shadow stay on the ground.
type Body = (Without<Wheel>, Without<Lying>, Without<Rocks>);

fn rock(
    mut commands: Commands,
    time: Res<Time>,
    mut things: Query<(Entity, &mut Rocks, &Children)>,
    mut parts: Query<(&mut Transform, Option<&Still>), Body>,
) {
    let seconds = time.delta_secs().min(LONGEST);
    for (thing, mut rocks, children) in &mut things {
        rocks.later(seconds);
        let is_over = rocks.is_over();
        for &part in children {
            let Ok((mut place, still)) = parts.get_mut(part) else { continue };
            let still = still.map_or(*place, |it| it.0);
            if is_over {
                *place = still;
                commands.entity(part).remove::<Still>();
            } else {
                *place = rocks.turns() * still;
                commands.entity(part).insert(Still(still));
            }
        }
        if is_over {
            commands.entity(thing).remove::<Rocks>();
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn furthest(springs: Springs, speed: f32) -> (f32, f32) {
        let mut rocks = Rocks::new(springs, speed, Vec2::X);
        let (mut most, mut seconds) = (0.0_f32, 0.0);
        while !rocks.is_over() && seconds < 10.0 {
            rocks.later(1.0 / 64.0);
            most = most.max(rocks.lean.length());
            seconds += 1.0 / 64.0;
        }
        (most, seconds)
    }

    #[test]
    fn a_harder_hit_leans_a_car_further_and_it_soon_stands_still() {
        let hit = |closing| Shock { obstacle: Obstacle::Vehicle, closing, clients: 0 }.given();
        let (slow, _) = furthest(CAR, hit(5.0));
        let (fast, seconds) = furthest(CAR, hit(14.0));
        assert!(slow < fast && fast > 0.05 && fast <= CAR.most, "{slow} and {fast}");
        assert!((1.0..5.0).contains(&seconds), "{seconds} s");
    }

    #[test]
    fn a_zebu_leans_and_soon_stands_firm() {
        let hit = Shock { obstacle: Obstacle::Cattle, closing: 12.0, clients: 0 };
        let (most, seconds) = furthest(HEAVY, hit.given());
        assert!((0.05..=HEAVY.most).contains(&most) && seconds < 4.0, "{most}, {seconds} s");
    }

    #[test]
    fn a_tree_trembles_less_than_a_car() {
        assert!(furthest(STEM, 14.0).0 < 0.04);
    }

    #[test]
    fn it_leans_the_way_it_is_pushed() {
        let mut rocks = Rocks::new(CAR, 1.0, Vec2::new(1.0, 0.5));
        rocks.later(1.0 / 64.0);
        let top = rocks.turns().transform_point(Vec3::Y * 2.0);
        assert!(top.x > 0.0 && top.z > 0.0, "{top}");
    }
}
