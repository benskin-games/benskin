//! Slopes and holes show by day and by night.

use super::*;

/// How bright the camera sees ground that faces along `normal`: at 1, in its own colour.
fn brightness(app: &mut App, normal: Vec3) -> f32 {
    let world = app.world_mut();
    let sky = world.resource::<GlobalAmbientLight>().brightness;
    let mut suns = world.query::<(&DirectionalLight, &Transform)>();
    // All parts of the sunlight come from the same side.
    let illuminance: f32 = suns.iter(world).map(|(sun, _)| sun.illuminance).sum();
    let (_, at) = suns.iter(world).next().unwrap();
    let sunlight = illuminance * normal.dot(-*at.forward()).max(0.0) / PI;
    let level = (illuminance * -at.forward().y / PI + sky) * Exposure::default().exposure();
    (sunlight + sky) * Exposure::default().exposure() + bounce::share(normal) * level
}

/// Which way the nearby ground seems to face at `x`, `z`.
fn seen_normal(app: &mut App, x: f32, z: f32) -> Vec3 {
    let world = app.world_mut();
    let mut pieces = world.query_filtered::<(&Transform, &Mesh3d), With<Ground>>();
    let meshes = world.resource::<Assets<Mesh>>();
    let at = Vec2::new(x, z);
    let corners = pieces.iter(world).flat_map(|(piece, mesh)| {
        let mesh = meshes.get(&mesh.0).unwrap();
        let read = |id| mesh.attribute(id).unwrap().as_float3().unwrap();
        let places = read(Mesh::ATTRIBUTE_POSITION).iter();
        places.zip(read(Mesh::ATTRIBUTE_NORMAL)).map(|(place, normal)| {
            let place = Vec3::from(*place) + piece.translation;
            (place.xz().distance(at), Vec3::from(*normal))
        })
    });
    corners.min_by(|(near, _), (far, _)| near.total_cmp(far)).unwrap().1
}

#[test]
fn light_and_shade_show_a_pothole() {
    let mut app = dressed_street();
    // The first pothole of the street, as the player comes from +z.
    let hole = street::hole(1.6, -35.0);
    let mut wall = |towards: f32| {
        let normal = seen_normal(&mut app, hole.x, hole.z + towards * hole.half_length / 2.0);
        brightness(&mut app, normal)
    };
    let (near, far) = (wall(1.0), wall(-1.0));
    println!("near wall {near}, far wall {far}");
    assert!(far > 1.5 * near, "{near} looks like {far}");
}

#[test]
fn level_ground_gets_the_light_that_the_film_expects() {
    let mut app = dressed_street();
    let level = brightness(&mut app, Vec3::Y);
    assert!((level - 1.0).abs() < 0.05, "level ground is {level} as bright");
    let world = app.world_mut();
    let mut cameras = world.query::<&Tonemapping>();
    assert_eq!(*cameras.single(world).unwrap(), Tonemapping::AcesFitted);
}

/// Black ground would hide what lies on it.
#[test]
fn no_slope_turns_black() {
    let mut app = dressed_street();
    let relief = app.world().resource::<Shape>().0.clone();
    let places = (-2_400..=2_400i16).flat_map(|along| {
        (-24..=24i16).map(move |across| (f32::from(across) * 0.25, f32::from(along) * 0.125))
    });
    let normals: Vec<_> = places.map(|(x, z)| shown_normal(&relief, x, z, NEAR_REACH)).collect();
    let darkest = normals.into_iter().map(|normal| brightness(&mut app, normal));
    let darkest = darkest.min_by(f32::total_cmp).unwrap();
    println!("darkest slope {darkest}");
    assert!(darkest > 0.35, "{darkest}");
}

/// Every half hour from the morning to the moment when the lamps are up.
fn hours() -> impl Iterator<Item = f32> {
    (0..=26u8).map(|half| MORNING + f32::from(half) / 2.0)
}

/// The walls of a hole that face the player who comes from +z, one who comes from -z, and the
/// two sides of the street.
fn walls(app: &mut App, hole: &Hole) -> [Vec3; 4] {
    let (x, z) = (hole.half_width / 2.0, hole.half_length / 2.0);
    [(0.0, -z), (0.0, z), (-x, 0.0), (x, 0.0)]
        .map(|(aside, along)| seen_normal(app, hole.x + aside, hole.z + along))
}

#[test]
fn a_pothole_has_a_light_and_a_dark_side_until_the_sun_sets() {
    let hole = street::hole(1.6, -35.0);
    for hour in hours().filter(|hour| *hour <= 18.0) {
        let mut app = dressed_street_at(hour);
        let seen = walls(&mut app, &hole).map(|normal| brightness(&mut app, normal));
        let light = seen.into_iter().fold(f32::MIN, f32::max);
        let dark = seen.into_iter().fold(f32::MAX, f32::min);
        println!("at {hour}: {seen:?}");
        assert!(light > 1.4 * dark, "at {hour}: {light} looks like {dark}");
    }
}

/// The first potholes are the gentlest: a player saw them least of all.
#[test]
fn the_light_shows_a_pothole_well_by_day_and_by_night() {
    for hour in [9.0, 13.0, 17.0, NIGHT] {
        let mut app = dressed_street_at(hour);
        for hole in [street::hole(1.6, -35.0), street::hole(-1.6, -78.0)] {
            let seen = walls(&mut app, &hole).map(|normal| brightness(&mut app, normal));
            let light = seen.into_iter().fold(f32::MIN, f32::max);
            let dark = seen.into_iter().fold(f32::MAX, f32::min);
            println!("at {hour}, hole at {}: {}", hole.z, light / dark);
            assert!(light > 1.55 * dark, "at {hour}: {light} looks like {dark}");
        }
    }
}

#[test]
fn a_speed_bump_has_a_light_and_a_dark_side() {
    for hour in [9.0, 13.0, 17.0, NIGHT] {
        let mut app = dressed_street_at(hour);
        let world = app.world_mut();
        let mut bumps = world.query::<(&Bump, &Mesh3d)>();
        let built = |(bump, _): &(&Bump, &Mesh3d)| bump.0 == BumpKind::Built;
        let (_, mesh) = bumps.iter(world).find(built).unwrap();
        let mesh = world.resource::<Assets<Mesh>>().get(&mesh.0).unwrap();
        let normals = mesh.attribute(Mesh::ATTRIBUTE_NORMAL).unwrap().as_float3().unwrap();
        let normals: Vec<Vec3> = normals.iter().map(|&normal| Vec3::from(normal)).collect();
        assert!(!normals.is_empty());
        let seen: Vec<_> = normals.into_iter().map(|normal| brightness(&mut app, normal)).collect();
        let light = seen.iter().copied().fold(f32::MIN, f32::max);
        let dark = seen.iter().copied().fold(f32::MAX, f32::min);
        println!("at {hour}: {}", light / dark);
        assert!(light > 2.0 * dark, "at {hour}: {light} looks like {dark}");
    }
}

#[test]
fn at_no_hour_does_a_slope_turn_black() {
    let steepest = [Vec3::X, Vec3::NEG_X, Vec3::Z, Vec3::NEG_Z]
        .map(|side| (Vec3::Y + side * STEEPEST_SHOWN).normalize());
    for hour in hours() {
        let darkest = if hour <= 18.0 { 0.35 } else { 0.15 };
        let mut app = dressed_street_at(hour);
        for normal in steepest {
            let seen = brightness(&mut app, normal);
            println!("at {hour}: {seen}");
            assert!(seen > darkest, "{seen} at {hour}");
        }
    }
}

/// How bright the headlamp makes ground that lies `ahead` of the bike and faces along
/// `normal`: what it throws on the road, and the light on what stands there, by the formula of Bevy
/// for a spot light.
fn headlamp_on(ahead: f32, normal: Vec3) -> f32 {
    let glass = Transform::from_translation(lamps::HEADLAMP_GLASS);
    let thrown = Beam::new(&lamps::HEADLAMP_BEAM, &glass.into(), Hue::Warm, 1.0)
        .thrown(Vec3::NEG_Z * ahead, normal);
    let (beam, place) = lamps::headlamp();
    let place = glass * place;
    let away = Vec3::new(0.0, 0.0, -ahead) - place.translation;
    let distance = away.length();
    let towards = away / distance;
    let (inner, outer) = (beam.inner_angle.cos(), beam.outer_angle.cos());
    let cone = ((place.forward().dot(towards) - outer) / (inner - outer)).clamp(0.0, 1.0);
    let fades = (1.0 - (distance / beam.range).powi(4)).clamp(0.0, 1.0);
    let strength = (cone * fades / distance).powi(2) * HEADLAMP_POWER / (4.0 * PI);
    thrown + strength * normal.dot(-towards).max(0.0) / PI * Exposure::default().exposure()
}

/// Without any street lamp, as between two of them on the lowest tier.
#[test]
fn at_night_a_pothole_shows_early_enough_to_brake() {
    const REACTION: f32 = 1.0;
    let speed = 0.3 * TOP_SPEED;
    let stops_in = speed * REACTION + speed * speed / (2.0 * ACCELERATION);
    let hole = street::hole(1.6, -35.0);
    let mut app = dressed_street_at(NIGHT);
    let [facing, away, ..] = walls(&mut app, &hole);
    let whole = lamps::power(Broken::default());
    let broken = lamps::power(Broken::default().with(Part::Headlamp));
    for (facing, away, side, power) in
        [(facing, away, 1.0, whole), (away, facing, -1.0, whole), (facing, away, 1.0, broken)]
    {
        // The headlamp always looks towards -z here, so turn the ground instead.
        let turned = |normal: Vec3| normal * Vec3::new(1.0, 1.0, side);
        for ahead in [stops_in + 1.0, 8.0, 12.0] {
            let mut seen =
                |normal| brightness(&mut app, normal) + power * headlamp_on(ahead, turned(normal));
            let (light, dark) = (seen(facing), seen(away));
            println!("{ahead} m ahead: {light} beside {dark}");
            assert!(light > 1.4 * dark, "{ahead} m ahead: {light} looks like {dark}");
        }
    }
}
