//! The far look of the ground changes while the player rides, without a hole and without a wait.

use std::time::Instant;

use bevy::ecs::system::RunSystemOnce;

use super::{ahead::put_the_bike, *};
use crate::{
    ground::Stretch,
    view::{
        ahead::{Ahead, has_its_shape},
        dressing::Dressed,
        far_look::StandsIn,
        joined::FarGround,
    },
};

/// How many stretches show nothing at all, and how many show the look that stands in for a while.
fn holes_and_stand_ins(app: &mut App) -> (usize, usize) {
    let count = |stretches: Query<(Entity, &Stretch, Option<&Ahead>)>,
                 dressed: Query<(), With<Dressed>>,
                 ground: Query<&FarGround>,
                 stand_ins: Query<&StandsIn>| {
        let key = |it: (f32, f32)| (it.0.to_bits(), it.1.to_bits());
        let there: HashSet<_> =
            ground.iter().flat_map(|it| it.squares.iter().map(|it| key(it.middle))).collect();
        let stands_in: HashSet<_> = stand_ins.iter().map(|it| it.0).collect();
        let far = stretches.iter().filter(|(_, it, ahead)| !has_its_shape(it, *ahead, &dressed));
        let holes = far.filter(|(entity, it, _)| {
            let mut squares = it.pieces.iter().flat_map(|it| it.squares());
            !stands_in.contains(entity) && !squares.all(|it| there.contains(&key(it)))
        });
        (holes.count(), stands_in.len())
    };
    app.world_mut().run_system_once(count).unwrap()
}

#[test]
fn the_far_ground_has_no_hole_while_another_thread_makes_it() {
    let mut app = dressed_street();
    app.update();
    assert_eq!(holes_and_stand_ins(&mut app), (0, 0));
    let mut waited = false;
    for (x, z) in [(0.0, -320.0), (-306.0, -10.0), (0.0, 0.0)] {
        put_the_bike(&mut app, Vec2::new(x, z));
        let start = Instant::now();
        let mut quiet = 0;
        // Until the threads have nothing more to do.
        while quiet < 30 {
            app.update();
            let (holes, stand_ins) = holes_and_stand_ins(&mut app);
            assert_eq!(holes, 0, "near {x}, {z}");
            waited |= stand_ins > 0;
            quiet = if stand_ins > 0 { 0 } else { quiet + 1 };
            assert!(start.elapsed() < Duration::from_secs(60), "the far ground never comes");
            std::thread::sleep(Duration::from_millis(2));
        }
    }
    assert!(waited, "no stretch lost its ruts");
}
