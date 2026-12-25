//! What closes the two openings of a yard, once its owner has had enough.

use avian3d::prelude::*;
use benskin_sim::{crash::Obstacle, shortcut::Barrier};
use bevy::prelude::*;

use super::{Owner, ROPE, Rope, TALL, WatchDog, Yard, Yards, standing};
use crate::{
    ground::Shape,
    on_foot::Player,
    parts::Obstructs,
    props::{BENCH_SIZE, bench},
};

/// Nobody closes or opens a way while the player is this close to it, in metres.
const UNSEEN: f32 = 22.0;
/// Where the owner stands behind a closed opening, and the dog beside them: how far behind it and how
/// far to their side, in metres.
const BEHIND: (f32, f32) = (1.3, 0.9);

/// Closes both openings of an owner who has had enough, and opens them again. Never in front of the
/// player, and never around him: he always sees a barrier from the road.
pub(super) fn close(
    mut commands: Commands,
    shape: Res<Shape>,
    player: Player<Without<Owner>>,
    mut yards: ResMut<Yards>,
    mut owners: Query<(&mut Owner, &mut Transform)>,
) {
    let player = player.place().translation.xz();
    for yard in &mut yards.bypass_change_detection().0 {
        let Some(owner) = yard.owner else { continue };
        let wanted = yard.temper.barrier();
        if yard.place.free().distance(player.x, player.y) < UNSEEN {
            continue;
        }
        for number in 0..yard.shut.len() {
            if yard.shut[number].as_ref().map(|it| it.0) == wanted {
                continue;
            }
            for thing in yard.shut[number].take().into_iter().flat_map(|(_, things)| things) {
                yard.benches.retain(|bench| bench.0 != thing);
                commands.entity(thing).try_despawn();
            }
            if let Some(barrier) = wanted {
                let things = shut(&mut commands, &shape, yard, number, barrier);
                yard.shut[number] = Some((barrier, things));
            }
        }
        let Ok((mut owner, mut body)) = owners.get_mut(owner) else { continue };
        let places = owners_places(yard, player);
        if owner.places != places {
            owner.places = places;
            owner.looks_at = if wanted.is_some() { player } else { places[0] * 2.0 - places[1] };
            *body = standing(&shape, places[0], owner.looks_at);
        }
    }
}

/// Behind the opening nearest to the player when it is closed, and in the yard when it is open.
fn owners_places(yard: &Yard, player: Vec2) -> [Vec2; 2] {
    if yard.temper.barrier().is_none() {
        let (stands, aside) = yard.place.owner();
        return [stands, aside].map(Vec2::from);
    }
    let [first, last] = [0, 1].map(|it| yard.opening(it).distance(player));
    let nearest = usize::from(last < first);
    let along =
        yard.place.openings[nearest].along + if nearest == 0 { BEHIND.0 } else { -BEHIND.0 };
    [Vec2::from(yard.place.way().point(along, BEHIND.1)); 2]
}

/// Puts a barrier into an opening, from one end of its wall to the other.
fn shut(
    commands: &mut Commands,
    shape: &Shape,
    yard: &mut Yard,
    number: usize,
    barrier: Barrier,
) -> Vec<Entity> {
    let (opening, way) = (yard.place.openings[number], yard.place.way());
    let (left, right) = opening.open;
    let ahead = Vec2::from(way.ahead());
    let across = Quat::from_rotation_y(-ahead.x.atan2(-ahead.y));
    let at = |along: f32, across: f32| Vec2::from(way.point(along, across));
    let on_the_ground = |at: Vec2| {
        Transform::from_xyz(at.x, shape.0.height(at.x, at.y), at.y).with_rotation(across)
    };
    if barrier == Barrier::Bench {
        // No bike fits between two of them.
        let count = ((left + right) / BENCH_SIZE.x).round().max(1.0) as u8;
        let step = (left + right) / f32::from(count);
        let places = (0..count).map(|it| at(opening.along, (f32::from(it) + 0.5) * step - left));
        let benches: Vec<_> = places
            .map(|at| (commands.spawn(bench(at.x, at.y)).insert(on_the_ground(at)).id(), at))
            .collect();
        yard.benches.extend(&benches);
        return benches.into_iter().map(|bench| bench.0).collect();
    }
    let length = left + right;
    let solid = Collider::cuboid(length, ROPE, 0.12);
    let rope = commands.spawn((
        Name::new("Rope across a yard"),
        Rope { length },
        Obstructs(Obstacle::Wood),
        RigidBody::Static,
        Collider::compound(vec![(Vec3::Y * ROPE / 2.0, Quat::IDENTITY, solid)]),
        on_the_ground(at(opening.along, (right - left) / 2.0)),
        Visibility::default(),
    ));
    let mut things = vec![rope.id()];
    if barrier == Barrier::Dog {
        let inside = if number == 0 { 1.0 } else { -1.0 };
        let dog = at(opening.along + inside * BEHIND.0, -BEHIND.1);
        let looks_at = at(opening.along - inside * 10.0, 0.0);
        let mut place = standing(shape, dog, looks_at);
        place.translation.y -= TALL / 2.0;
        let dog = (Name::new("Watchdog"), WatchDog, place, Visibility::default());
        things.push(commands.spawn(dog).id());
    }
    things
}
