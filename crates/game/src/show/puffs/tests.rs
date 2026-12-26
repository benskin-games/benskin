use benskin_sim::{
    parts::{Broken, Part},
    quality::Level,
};

use super::*;
use super::{
    drawing::mesh_of,
    pool::{Due, HALF_VIEW, SLOWEST, dust_of},
};
use crate::view::CREAM;

fn puffs(most: u16) -> Puffs {
    Puffs { most, ..Puffs::default() }
}

fn rolls(speed: f32) -> Rolls {
    Rolls { tyre: OF_A_BIKE[1], ground: Vec3::ZERO, ridden: Vec3::NEG_Z * speed, deep: 0.0 }
}

#[test]
fn no_more_puffs_live_than_the_level_can_pay_for() {
    for level in Level::ALL {
        let most = level.settings().puffs;
        let mut puffs = puffs(most);
        for _ in 0..2 * most {
            puffs.dust(rolls(10.0), 0.5, CREAM);
        }
        assert_eq!(puffs.alive.len(), usize::from(most), "{level:?}");
    }
}

#[test]
fn every_puff_goes_away() {
    let mut puffs = puffs(PUFFS);
    puffs.splash(Vec3::ZERO);
    puffs.spray(Vec3::ZERO, Vec3::NEG_Z, Color::WHITE);
    puffs.dust(rolls(1.0), 0.5, CREAM);
    puffs.gust(Vec3::ZERO, 1.0, CREAM);
    puffs.smoke(Vec3::ZERO, Vec3::NEG_Z);
    assert_eq!(puffs.alive.len(), 5);
    puffs.step(5.0);
    assert!(puffs.alive.is_empty(), "{:?}", puffs.alive);
}

#[test]
fn a_puff_comes_and_goes_without_a_jump() {
    let mut puffs = puffs(PUFFS);
    puffs.gust(Vec3::ZERO, 1.0, CREAM);
    let mut puff = puffs.alive[0];
    let mut before = 0.0;
    while puff.age < puff.life {
        assert!((puff.alpha_now() - before).abs() < 0.1, "at {} s", puff.age);
        before = puff.alpha_now();
        puff.step(0.03);
    }
    assert!(before < 0.05, "{before} is left at the end");
}

#[test]
fn only_dry_ground_gives_dust_and_a_strong_sun_gives_more() {
    assert_eq!(dust_of(Surface::Dust, 0.5, 1.0), 0.0);
    assert_eq!(dust_of(Surface::WetEarth, 0.0, 1.0), 0.0);
    assert!(dust_of(Surface::Dust, 0.0, 1.0) > 1.5 * dust_of(Surface::Dust, 0.0, 0.0));
    assert!(dust_of(Surface::Asphalt, 0.0, 1.0) < dust_of(Surface::RedEarth, 0.0, 1.0));
}

#[test]
fn a_bike_smokes_from_the_second_broken_part_and_more_with_each_one() {
    let one = Broken::default().with(Part::Mirror);
    let two = one.with(Part::Seat);
    assert_eq!((smoke_of(Broken::default()), smoke_of(one)), (0.0, 0.0));
    assert!(0.0 < smoke_of(two) && smoke_of(two) < smoke_of(Broken::ALL));
    assert_eq!(smoke_of(Broken::ALL), 1.0);
    assert!(smoke_of(two) < smoke_of(Broken::default().with(Part::Engine)));
}

#[test]
fn a_puddle_splashes_to_both_sides_of_the_wheel() {
    let mut puffs = puffs(PUFFS);
    for _ in 0..60 {
        puffs.sheet(Vec3::ZERO, Vec3::NEG_Z * 8.0, 1.0, Color::WHITE);
    }
    let left = puffs.alive.iter().filter(|puff| puff.velocity.x < 0.0).count();
    assert!((15..=45).contains(&left), "{left} of 60 fly to the left");
    assert!(puffs.alive.iter().all(|puff| puff.velocity.y > 0.0));
}

#[test]
fn a_stopped_bike_throws_nothing_up() {
    assert_eq!((thrown_at(0.0), thrown_at(SLOWEST), thrown_at(30.0)), (0.0, 0.0, 1.0));
}

#[test]
fn a_rate_gives_as_many_things_at_every_frame_rate() {
    for frames in [30u16, 60, 144] {
        let mut due = Due::default();
        let given: u16 = (0..frames * 10).map(|_| due.take(7.0, 1.0 / f32::from(frames))).sum();
        assert!((69..=70).contains(&given), "{given} at {frames} frames per second");
    }
}

#[test]
fn drops_hit_the_ground_that_the_camera_sees() {
    let camera = Transform::from_xyz(3.0, 4.0, 8.0).looking_at(Vec3::new(9.0, 2.0, 8.0), Vec3::Y);
    let mut puffs = puffs(PUFFS);
    for _ in 0..200 {
        let at = puffs.place_ahead(&camera, SPLASHES_SEEN) - camera.translation.xz();
        assert!((SPLASHES_SEEN.start - 0.01..SPLASHES_SEEN.end + 0.01).contains(&at.length()));
        assert!(at.normalize().dot(Vec2::X) > HALF_VIEW.cos() - 0.01, "{at} is out of view");
    }
}

#[test]
fn a_puff_is_a_square_that_faces_the_camera() {
    let camera = Transform::from_xyz(0.0, 4.0, 8.0).looking_at(Vec3::Y, Vec3::Y);
    let mut puffs = puffs(PUFFS);
    puffs.splash(Vec3::ZERO);
    let mesh = mesh_of(&puffs.alive, &camera, Vec3::ONE);
    assert_eq!(mesh.indices().unwrap().len(), 6);
    let corners = mesh.attribute(Mesh::ATTRIBUTE_POSITION).unwrap().as_float3().unwrap();
    for corner in corners {
        assert!(Vec3::from_array(*corner).dot(*camera.forward()).abs() < 1e-5);
    }
}

#[test]
fn a_cloud_never_covers_the_camera_and_a_small_drop_still_shows() {
    let camera = Transform::default();
    let mut puffs = puffs(PUFFS);
    // A cloud stands on its ground, so its middle is about at the camera.
    puffs.gust(Vec3::NEG_Y, 1.0, CREAM);
    assert_eq!(mesh_of(&puffs.alive, &camera, Vec3::ONE).indices().unwrap().len(), 0);
    puffs.splash(Vec3::NEG_Z * 0.5);
    assert_eq!(mesh_of(&puffs.alive, &camera, Vec3::ONE).indices().unwrap().len(), 6);
}
