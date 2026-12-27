//! Rides and walks into the places that look open, without a window.

use std::time::Duration;

use avian3d::prelude::{LinearVelocity, Position, Rotation};
use benskin::{
    SimulationPlugin,
    bike::{self, Bike, Controls},
    ground::{Shape, Town},
    on_foot::{ChangeSeat, HEIGHT, OnFoot, Steps},
    parts::WORKSHOP,
};
use benskin_sim::{
    map::{Building, BuildingKind},
    on_foot::Push,
};
use bevy::{prelude::*, time::TimeUpdateStrategy};

const FRAMES_PER_SECOND: f32 = 64.0;
/// The most buildings of one kind that a test tries. Something may stand in the way of one.
const TRIES: usize = 6;
/// How long the driver may take to get off or on, in seconds.
const GETS_OFF: f32 = 1.6;

struct Street(App);

/// A place on the ground and which way its front looks.
#[derive(Clone, Copy)]
struct Front {
    middle: Vec2,
    towards: Vec2,
}

impl Front {
    fn of(it: &Building) -> Self {
        Self { middle: it.area.middle().into(), towards: Vec2::from(it.towards).normalize() }
    }

    /// Where a point is that is this far to the right and in front of the middle, seen by someone
    /// who looks as the building does along `+z`.
    fn outside(self, at: Vec2) -> Vec2 {
        self.middle + self.turned(at)
    }

    fn turned(self, at: Vec2) -> Vec2 {
        Vec2::new(self.towards.y, -self.towards.x) * at.x + self.towards * at.y
    }

    /// The same point, seen from the building.
    fn inside(self, at: Vec2) -> Vec2 {
        let away = at - self.middle;
        Vec2::new(away.dot(Vec2::new(self.towards.y, -self.towards.x)), away.dot(self.towards))
    }
}

impl Street {
    fn new() -> Self {
        let mut app = App::new();
        app.add_plugins((MinimalPlugins, TransformPlugin, SimulationPlugin))
            .insert_resource(TimeUpdateStrategy::ManualDuration(Duration::from_micros(15_625)));
        app.finish();
        app.cleanup();
        app.update();
        Self(app)
    }

    fn wait(&mut self, seconds: f32) {
        (0..(seconds * FRAMES_PER_SECOND) as u32).for_each(|_| self.0.update());
    }

    /// Some buildings of this kind, with this look out of so many.
    fn fronts(&self, kind: BuildingKind, variant: Option<(u8, u8)>) -> Vec<Front> {
        let all = self.0.world().resource::<Town>().0.buildings();
        let all = all.iter().filter(|it| it.kind == kind);
        all.filter(|it| variant.is_none_or(|(look, looks)| it.variant % looks == look))
            .map(Front::of)
            .take(TRIES)
            .collect()
    }

    /// Puts the bike there, and gives the houses time to appear.
    fn put_the_bike(&mut self, at: Vec2, ahead: Vec2) {
        self.0.insert_resource(Controls::default());
        // The bike waits in the air until there is ground under it.
        for _ in 0..3 {
            let y = self.0.world().resource::<Shape>().0.height(at.x, at.y) + bike::SIZE.y / 2.0;
            let turn = Quat::from_rotation_y((-ahead.x).atan2(-ahead.y));
            let world = self.0.world_mut();
            let mut bikes = world
                .query_filtered::<(&mut Position, &mut Rotation, &mut LinearVelocity), With<Bike>>(
                );
            for (mut place, mut rotation, mut velocity) in bikes.iter_mut(world) {
                place.0 = Vec3::new(at.x, y + 0.05, at.y);
                *rotation = turn.into();
                velocity.0 = Vec3::ZERO;
            }
            self.wait(0.5);
        }
    }

    fn place<Who: Component>(&mut self) -> Vec3 {
        let world = self.0.world_mut();
        let mut who = world.query_filtered::<&Transform, With<Who>>();
        // No place is within any distance of `NAN`, so a test without this body fails.
        who.single(world).map_or(Vec3::NAN, |it| it.translation)
    }

    /// Rides this way for some seconds. Says where the bike ends.
    fn ride(&mut self, from: Vec2, ahead: Vec2, seconds: f32) -> Vec3 {
        self.put_the_bike(from, ahead);
        self.0.insert_resource(Controls { throttle: 0.6, steer: 0.0 });
        self.wait(seconds);
        self.0.insert_resource(Controls::default());
        self.place::<Bike>()
    }

    /// Gets off there and walks this way for some seconds. Says where the driver ends.
    fn walk(&mut self, from: Vec2, ahead: Vec2, seconds: f32) -> Vec3 {
        self.put_the_bike(from, ahead);
        self.0.world_mut().write_message(ChangeSeat);
        self.wait(GETS_OFF);
        let y = self.0.world().resource::<Shape>().0.height(from.x, from.y) + HEIGHT / 2.0;
        let world = self.0.world_mut();
        let mut walkers = world.query::<(&mut Position, &mut OnFoot)>();
        for (mut place, mut driver) in walkers.iter_mut(world) {
            // Away from the bike.
            place.0 = (from + ahead).extend(y + 0.05).xzy();
            driver.view = (-ahead.x).atan2(-ahead.y);
        }
        self.0.insert_resource(Steps(Push { right: 0.0, ahead: 0.6 }));
        self.wait(seconds);
        self.0.insert_resource(Steps::default());
        let end = self.place::<OnFoot>();
        // Back on the bike, for the next place.
        let bike = self.place::<Bike>();
        let world = self.0.world_mut();
        for mut place in world.query_filtered::<&mut Position, With<OnFoot>>().iter_mut(world) {
            place.0 = bike + Vec3::X;
        }
        self.wait(0.1);
        self.0.world_mut().write_message(ChangeSeat);
        self.wait(GETS_OFF);
        end
    }
}

#[test]
fn a_bike_rides_into_the_places_that_look_open() {
    let mut street = Street::new();
    let arch = Vec2::from_angle(82.5_f32.to_radians());
    let hall = Vec2::new(0.0, -6.91);
    let leg = Vec2::from_angle(-67.5_f32.to_radians());
    // The place, its look, where the bike starts, which way it goes, and how near it comes to where.
    let places = [
        (
            BuildingKind::Scrapyard,
            None,
            Vec2::new(-0.3, 7.0),
            Vec2::NEG_Y,
            Vec2::new(-0.3, 0.0),
            2.0,
        ),
        (BuildingKind::Unfinished, Some((0, 3)), Vec2::new(0.0, 7.5), Vec2::NEG_Y, Vec2::ZERO, 2.5),
        (BuildingKind::MarketHall, None, hall + 18.0 * arch, -arch, hall + 12.6 * arch, 0.7),
        (BuildingKind::WaterTower, None, 7.0 * leg, -leg, 1.5 * leg, 1.0),
        // Through the gate, and out on the other side of the passage.
        (
            BuildingKind::MosqueGate,
            None,
            Vec2::new(0.0, 8.0),
            Vec2::NEG_Y,
            Vec2::new(0.0, -6.0),
            4.0,
        ),
        // Between two posts, up to the basin.
        (
            BuildingKind::MosqueWash,
            None,
            Vec2::new(-1.35, 7.0),
            Vec2::NEG_Y,
            Vec2::new(-1.35, 1.9),
            0.9,
        ),
        (
            BuildingKind::PassageHouse,
            None,
            Vec2::new(0.95, 7.0),
            Vec2::NEG_Y,
            Vec2::new(0.95, -6.0),
            4.0,
        ),
    ];
    for (kind, look, from, ahead, to, near) in places {
        let ends: Vec<Vec2> = street
            .fronts(kind, look)
            .into_iter()
            .map(|it| it.inside(street.ride(it.outside(from), it.turned(ahead), 4.0).xz()))
            .collect();
        assert!(
            ends.iter().any(|it| it.distance(to) < near),
            "{kind:?}: the bike ends at {ends:?}"
        );
    }
}

#[test]
fn the_driver_walks_into_a_yard_a_veranda_and_the_repair_shop() {
    let mut street = Street::new();
    let yard = street.fronts(BuildingKind::Scrapyard, None);
    let veranda = street.fronts(BuildingKind::House, Some((1, 5)));
    let shop = vec![Front { middle: WORKSHOP - Vec2::X * 0.64, towards: Vec2::X }];
    let places = [
        ("yard", yard, Vec2::new(-0.3, 7.0), Vec2::new(-0.3, -2.0), 1.5),
        // Up a step of 34 cm.
        ("veranda", veranda, Vec2::new(2.5, 6.5), Vec2::new(2.5, 2.3), 0.5),
        ("repair shop", shop, Vec2::new(1.0, 5.0), Vec2::new(1.0, -0.2), 1.0),
    ];
    for (name, fronts, from, to, near) in places {
        let ends: Vec<Vec2> = fronts
            .into_iter()
            .map(|it| it.inside(street.walk(it.outside(from), it.turned(Vec2::NEG_Y), 5.0).xz()))
            .collect();
        assert!(
            ends.iter().any(|it| it.distance(to) < near),
            "{name}: the driver ends at {ends:?}"
        );
    }
}
