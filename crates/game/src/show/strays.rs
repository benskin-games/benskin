//! The cats, ducks, egrets, donkeys and the camel beside the streets. Their rule is in
//! `benskin_sim::strays`. They change nothing in the ride, so the light levels leave them out, and
//! never load their models.

use avian3d::prelude::{LinearVelocity, TransformInterpolation};
use benskin_sim::{
    map::Area,
    strays::{Animal, Home, Kind, homes},
    watering::Passing,
};
use benskin_streaming::domain::near::Band;
use bevy::prelude::*;

use crate::{
    bike::{self, Bike},
    chase::{self, Chaser},
    crossing::{Crossing, RealBike},
    floored::Floored,
    footing::Footing,
    games::OpenGame,
    ground::{Shape, Town},
    noise::{self, Hears},
    on_foot::OnFoot,
    quality::QualityChoice,
    seeds::{Behaviour, Seeds},
    stir::Wades,
    walking::{DrawnNear, Going, Model, Variant},
    work::Work,
};

/// Distance to the player under which a small animal and a large one are there and act, and distance
/// over which nobody sees them, in metres.
const SMALL: Band = Band { enter: 45.0, leave: 52.0 };
const LARGE: Band = Band { enter: 90.0, leave: 100.0 };
/// So many come to a new map in one frame.
const AT_ONCE: usize = 2;
/// How fast an animal turns, per second.
const TURNING: f32 = 5.0;
/// Half the ground that an animal with a temper keeps for itself, in metres.
const ROOM_OF_A_CHASER: f32 = 1.4;

/// Shows the animals beside the streets.
pub struct StraysPlugin;

impl Plugin for StraysPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(
            Update,
            (
                // They leave with their map, and the next one has its own. A new level brings them
                // all by itself.
                look_for_homes
                    .run_if(resource_changed::<Town>)
                    .run_if(not(resource_exists_and_changed::<QualityChoice>)),
                follow_the_tier.run_if(resource_exists_and_changed::<QualityChoice>),
                move_in,
            )
                .chain()
                .run_if(resource_exists::<QualityChoice>),
        )
        .init_resource::<MovesIn>()
        .init_resource::<Seeds>()
        // The homes keep away from those who cross and from the animals with a temper.
        .add_systems(
            OpenGame,
            (clear, follow_the_tier.run_if(resource_exists::<QualityChoice>))
                .chain()
                .after(chase::spawn),
        )
        .add_systems(FixedUpdate, live);
        // The rule moves them 64 times a second. This shows them moving smoothly on a fast screen.
        app.register_required_components::<Stray, TransformInterpolation>();
    }
}

/// An animal beside a street.
#[derive(Component)]
pub struct Stray {
    animal: Animal,
    near: bool,
}

impl Stray {
    /// Which animal it is.
    #[must_use]
    pub fn kind(&self) -> Kind {
        self.animal.kind()
    }
}

fn model(kind: Kind) -> Model {
    match kind {
        Kind::Cat => Model::Cat,
        Kind::Duck => Model::Duck,
        Kind::Egret => Model::Egret,
        Kind::Donkey => Model::Donkey,
        Kind::Camel => Model::Camel,
    }
}

/// How they stir the water that they walk through.
fn wades(kind: Kind) -> Wades {
    let (strength, stride) = match kind {
        Kind::Cat => (0.12, 0.2),
        Kind::Duck => (0.15, 0.12),
        Kind::Egret => (0.1, 0.25),
        Kind::Donkey => (0.45, 0.4),
        Kind::Camel => (0.5, 0.6),
    };
    Wades { strength, stride }
}

fn band(kind: Kind) -> Band {
    match kind {
        Kind::Cat | Kind::Duck | Kind::Egret => SMALL,
        Kind::Donkey | Kind::Camel => LARGE,
    }
}

/// In another game, other animals live beside the streets.
fn clear(mut commands: Commands, here: Query<Entity, With<Stray>>) {
    here.iter().for_each(|stray| commands.entity(stray).despawn());
}

/// Brings the animals on a level that can pay for them, and takes them away on the others.
/// Who lives on the ground of a map already.
type Neighbours<'w, 's> =
    (Query<'w, 's, &'static Crossing>, Query<'w, 's, &'static Transform, With<Chaser>>);

/// The ground that these take.
fn ground_of((crossings, chasers): &Neighbours) -> Vec<Area> {
    let parties = crossings.iter().map(|party| party.kind().ground(party.along()));
    let room = (ROOM_OF_A_CHASER, ROOM_OF_A_CHASER);
    let others = chasers.iter().map(|it| Area::around((it.translation.x, it.translation.z), room));
    parties.chain(others).collect()
}

/// The animals of a map that the player just came to. Another thread looks for their homes, and then
/// they come a few at a time, so that no frame is late.
#[derive(Resource, Default)]
struct MovesIn {
    homes: Option<Work<Vec<Home>>>,
    left: Vec<(u16, Home)>,
}

fn look_for_homes(
    (tier, town, seeds): (Res<QualityChoice>, Res<Town>, Res<Seeds>),
    neighbours: Neighbours,
    mut moves_in: ResMut<MovesIn>,
) {
    *moves_in = MovesIn::default();
    if tier.level().is_light() {
        return;
    }
    let (map, seed) = (town.0.clone(), seeds.of(Behaviour::HomesOfStrays));
    let others = ground_of(&neighbours);
    moves_in.homes = Some(Work::aside(move || homes(&map, seed, others)));
}

fn move_in(
    mut commands: Commands,
    tier: Res<QualityChoice>,
    (shape, seeds): (Res<Shape>, Res<Seeds>),
    here: Query<(), With<Stray>>,
    mut moves_in: ResMut<MovesIn>,
) {
    if moves_in.homes.as_ref().is_some_and(Work::is_ready)
        && let Some(homes) = moves_in.homes.take()
    {
        // Another quality may have brought them all already.
        let is_wanted = here.is_empty() && !tier.level().is_light();
        moves_in.left = (0..).zip(homes.finish()).filter(|_| is_wanted).collect();
    }
    let rest = moves_in.left.len().saturating_sub(AT_ONCE);
    for (number, home) in moves_in.left.drain(rest..) {
        bring(&mut commands, &shape, &seeds, number, home);
    }
}

fn follow_the_tier(
    mut commands: Commands,
    tier: Res<QualityChoice>,
    (town, shape, seeds): (Res<Town>, Res<Shape>, Res<Seeds>),
    neighbours: Neighbours,
    here: Query<Entity, With<Stray>>,
    mut moves_in: ResMut<MovesIn>,
) {
    *moves_in = MovesIn::default();
    if tier.level().is_light() {
        here.iter().for_each(|stray| commands.entity(stray).despawn());
        return;
    }
    if !here.is_empty() {
        return;
    }
    let homes = homes(&town.0, seeds.of(Behaviour::HomesOfStrays), ground_of(&neighbours));
    for (number, home) in (0..).zip(homes) {
        bring(&mut commands, &shape, &seeds, number, home);
    }
}

fn bring(commands: &mut Commands, shape: &Shape, seeds: &Seeds, number: u16, home: Home) {
    let animal = Animal::new(home, seeds.of(Behaviour::Strays) ^ u64::from(number));
    let model = model(animal.kind());
    let [variant, _] = number.to_le_bytes();
    commands
        .spawn((
            Name::new(format!("{:?}", animal.kind())),
            place(shape, &animal),
            Hears::new(animal.kind(), number.into()),
            wades(animal.kind()),
            DrawnNear(band(animal.kind()).leave),
            Stray { animal, near: false },
            Going::default(),
            Visibility::Hidden,
        ))
        .with_child((
            model,
            Variant { number: variant, ..default() },
            Transform::from_rotation(model.ahead()),
        ));
}

/// Where an animal stands and looks.
fn place(shape: &Shape, animal: &Animal) -> Transform {
    let ((x, z), towards) = (animal.at(), animal.facing());
    Transform::from_xyz(x, shape.0.height(x, z), z)
        .looking_to(Vec3::new(towards.0, 0.0, towards.1), Vec3::Y)
}

type Driver<'w, 's> = Single<'w, 's, &'static Transform, (With<OnFoot>, Without<Stray>)>;

/// Lets every animal near the player act, and shows where it is.
fn live(
    (time, shape, footing): (Res<Time>, Res<Shape>, Footing),
    player: Single<&Transform, (With<Bike>, Without<Stray>)>,
    driver: Option<Driver>,
    bikes: Query<(&Transform, &LinearVelocity), (RealBike, Without<Stray>)>,
    mut strays: Query<(&mut Stray, &mut Transform, &mut Visibility, &Hears, Option<&Floored>)>,
) {
    let seconds = time.delta_secs();
    let flat = |way: Vec3| (way.x, way.z);
    let bikes: Vec<_> = bikes
        .iter()
        .map(|(place, velocity)| Passing {
            at: flat(place.translation),
            velocity: flat(velocity.0),
            ahead: flat(bike::heading(place)),
        })
        .collect();
    let driver = driver.map(|driver| flat(driver.translation));
    let ground = footing.now();
    for (mut stray, mut body, mut visibility, hears, floored) in &mut strays {
        let far = player.translation.xz().distance(body.translation.xz());
        let near = band(stray.kind()).is_near(stray.near, far);
        if near != stray.near {
            stray.near = near;
            *visibility = if near { Visibility::Inherited } else { Visibility::Hidden };
        }
        if near {
            stray.animal.goes_on(ground.grip(body.translation));
            if let Some(alert) = noise::begins([hears], seconds) {
                stray.animal.hears(alert.reaction, alert.at, alert.left);
            }
            let seconds = seconds * Floored::pace(floored);
            let blend = 1.0 - (-TURNING * seconds).exp();
            stray.animal.step(&bikes, driver, seconds);
            let next = place(&shape, &stray.animal);
            *body = next.with_rotation(body.rotation.slerp(next.rotation, blend));
        }
    }
}

#[cfg(test)]
mod tests {
    use benskin_sim::{
        map::Map,
        quality::{Platform, Quality},
        relief::Relief,
    };

    use super::*;

    #[test]
    fn only_a_level_that_can_pay_for_them_has_animals_beside_the_streets() {
        let mut app = App::new();
        app.add_systems(Update, follow_the_tier)
            .init_resource::<Seeds>()
            .init_resource::<MovesIn>()
            .insert_resource(Town(Map::first(21)))
            .insert_resource(Shape(Relief::flat()));
        let mut count = |tier| {
            app.insert_resource(QualityChoice { tier, platform: Platform::Phone });
            app.update();
            app.world_mut().query::<&Stray>().iter(app.world()).count()
        };
        assert_eq!(count(Quality::Low), 0);
        assert!(count(Quality::Medium) > 50);
        assert_eq!(count(Quality::Low), 0);
    }

    #[test]
    fn each_map_that_the_player_comes_to_has_its_animals() {
        let mut app = App::new();
        app.add_plugins(StraysPlugin)
            .insert_resource(Town(Map::first(21)))
            .insert_resource(Shape(Relief::flat()))
            .insert_resource(QualityChoice { tier: Quality::Medium, platform: Platform::Phone });
        // The second one is for the map, which nobody asked about while the tier was new.
        app.update();
        app.update();
        let world = app.world_mut();
        let animals: Vec<_> = world.query_filtered::<Entity, With<Stray>>().iter(world).collect();
        // They leave with their map.
        for animal in &animals {
            world.despawn(*animal);
        }
        app.update();
        let world = app.world_mut();
        assert_eq!(world.query::<&Stray>().iter(world).count(), 0, "nothing changed");
        world.insert_resource(Town(Map::first(21)));
        app.update();
        // They come a few at a time.
        let end = std::time::Instant::now() + std::time::Duration::from_secs(60);
        let is_done = |it: &MovesIn| it.homes.is_none() && it.left.is_empty();
        while !is_done(app.world().resource()) && std::time::Instant::now() < end {
            app.update();
        }
        let world = app.world_mut();
        assert_eq!(world.query::<&Stray>().iter(world).count(), animals.len());
        assert!(animals.len() > 50);
    }
}
