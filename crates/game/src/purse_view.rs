//! The money on the screen: cash beside a banknote, in the yellow of what a thief could take, and
//! mobile money beside a phone. It shows for two seconds when the money changes, and while the
//! bike has stopped. Also the kiosk, in grey boxes.

use avian3d::prelude::LinearVelocity;
use benskin_sim::wallet::Wallet;
use bevy::{
    camera::CameraUpdateSystems, prelude::*, transform::TransformSystems, window::PrimaryWindow,
};

use crate::{
    bike::Bike,
    client::Client,
    purse::{KIOSK_SIZE, Kiosk, Purse},
    rides::Travels,
    runaway_view::{Fare, Looks, coin_beside},
    view::{CHARCOAL, CREAM, RIPE_PLANTAIN, painted},
};

/// How long the money shows after it changed, in seconds.
const SHOWN_SECONDS: f32 = 2.0;
/// A bike slower than this has stopped, in metres per second.
const STOPPED: f32 = 0.1;

// Sizes are in logical pixels.
/// Below the edge of the screen, and any rounded corner.
const TOP: f32 = 22.0;
const DIGIT: Vec2 = Vec2::new(11.0, 18.0);
/// From one digit to the next.
const STEP: f32 = 16.5;
/// More room between thousands.
const THOUSANDS: f32 = 5.0;
const ICON: f32 = 34.0;
/// Between the cash and the mobile money.
const APART: f32 = 22.0;
/// From one line to the next.
const LINE: f32 = 27.0;

/// The amounts, over the street.
#[derive(Default, Reflect, GizmoConfigGroup)]
struct Amounts;
/// Their dark edge, which reads on dust and on the sky.
#[derive(Default, Reflect, GizmoConfigGroup)]
struct Edges;

/// Shows the money and the kiosk.
pub struct PurseViewPlugin;

impl Plugin for PurseViewPlugin {
    fn build(&self, app: &mut App) {
        app.insert_gizmo_config(Edges, GizmoConfig { depth_bias: -0.99, ..default() })
            .insert_gizmo_config(Amounts, GizmoConfig { depth_bias: -1.0, ..default() })
            .add_systems(Update, (dress_the_kiosk, give_fares, show_fares, fit_lines_to_screen))
            .add_systems(
                PostUpdate,
                draw.after(TransformSystems::Propagate).after(CameraUpdateSystems),
            );
    }
}

fn dress_the_kiosk(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    kiosks: Query<Entity, (With<Kiosk>, Without<Mesh3d>)>,
) {
    for kiosk in &kiosks {
        let mut mesh = painted(Cuboid::from_size(KIOSK_SIZE).into(), RIPE_PLANTAIN);
        let sign = Cuboid::new(KIOSK_SIZE.x + 0.5, 0.6, KIOSK_SIZE.z + 0.5);
        let counter = Cuboid::new(KIOSK_SIZE.x + 0.3, 0.15, KIOSK_SIZE.z + 0.3);
        for (part, color, up) in [(sign, CHARCOAL, 1.4), (counter, CREAM, -0.2)] {
            // All parts have the same attributes, so merging them cannot fail.
            let _ = mesh.merge(&painted(part.into(), color).translated_by(Vec3::Y * up));
        }
        commands
            .entity(kiosk)
            .insert((Mesh3d(meshes.add(mesh)), MeshMaterial3d(materials.add(Color::WHITE))));
    }
}

fn give_fares(
    mut commands: Commands,
    looks: Res<Looks>,
    clients: Query<Entity, (With<Client>, Added<Travels>)>,
) {
    for client in &clients {
        commands
            .entity(client)
            .insert_if_new(Visibility::default())
            .with_child(coin_beside(&looks));
    }
}

/// A client who is there holds the fare up until the bike stops.
fn show_fares(
    clients: Query<(&Travels, &Children)>,
    mut fares: Query<&mut Visibility, With<Fare>>,
) {
    for (travels, children) in &clients {
        let shown = if travels.has_arrived() { Visibility::Inherited } else { Visibility::Hidden };
        for child in children {
            if let Ok(mut visibility) = fares.get_mut(*child) {
                visibility.set_if_neq(shown);
            }
        }
    }
}

/// Lines are as thick on a sharp screen as on an ordinary one.
fn fit_lines_to_screen(
    mut store: ResMut<GizmoConfigStore>,
    window: Single<&Window, (With<PrimaryWindow>, Changed<Window>)>,
) {
    store.config_mut::<Amounts>().0.line.width = 2.5 * window.scale_factor();
    store.config_mut::<Edges>().0.line.width = 5.0 * window.scale_factor();
}

/// Which change shows, and how long it has.
#[derive(Default)]
struct Shown {
    changes: u32,
    since: f32,
}

fn draw(
    (mut amounts, mut edges): (Gizmos<Amounts>, Gizmos<Edges>),
    time: Res<Time>,
    purse: Res<Purse>,
    mut shown: Local<Shown>,
    bike: Single<&LinearVelocity, With<Bike>>,
    window: Single<&Window, With<PrimaryWindow>>,
    camera: Single<(&Camera, &GlobalTransform), With<Camera3d>>,
) {
    if purse.changes() == 0 {
        return;
    }
    if shown.changes != purse.changes() {
        *shown = Shown { changes: purse.changes(), since: 0.0 };
    }
    shown.since += time.delta_secs();
    let changed = shown.since <= SHOWN_SECONDS;
    if !changed && bike.length() >= STOPPED {
        return;
    }
    let (camera, place) = *camera;
    let in_front = |at: Vec2| Some(camera.viewport_to_world(place, at).ok()?.get_point(1.0));
    let change = changed.then_some(purse.last_change());
    for (color, stroke) in picture(purse.wallet(), change, window.width()) {
        let points: Vec<_> = stroke.into_iter().filter_map(in_front).collect();
        edges.linestrip(points.iter().copied(), CHARCOAL);
        amounts.linestrip(points, color);
    }
}

/// A line through these points of the screen.
type Stroke = Vec<Vec2>;

/// The money of the player, in the middle of the top of a screen this wide.
fn picture(wallet: Wallet, change: Option<i64>, width: f32) -> Vec<(Color, Stroke)> {
    let (cash, mobile) = (number(wallet.cash, false), number(wallet.mobile, false));
    let left = (width - cash.1 - mobile.1 - 2.0 * ICON - APART) / 2.0;
    let phone = left + ICON + cash.1 + APART;
    let mut strokes = Vec::new();
    let mut put = |color, what: Vec<Stroke>, x: f32, y: f32| {
        let at = Vec2::new(x, y);
        strokes.extend(
            what.into_iter()
                .map(|line| (color, line.into_iter().map(|point| point + at).collect::<Stroke>())),
        );
    };
    put(RIPE_PLANTAIN, banknote(), left, TOP);
    put(RIPE_PLANTAIN, cash.0, left + ICON, TOP);
    put(CREAM, telephone(), phone, TOP);
    put(CREAM, mobile.0, phone + ICON, TOP);
    if let Some(change) = change {
        let (digits, wide) = number(change, true);
        put(CREAM, digits, (width - wide) / 2.0, TOP + LINE);
    }
    strokes
}

fn rectangle(from: Vec2, to: Vec2) -> Stroke {
    vec![from, Vec2::new(to.x, from.y), to, Vec2::new(from.x, to.y), from]
}

fn banknote() -> Vec<Stroke> {
    let middle = Vec2::new(12.0, 9.0);
    let coin = (0..=12u8).map(|side| {
        middle + Vec2::from_angle(f32::from(side) * std::f32::consts::TAU / 12.0) * 3.0
    });
    vec![rectangle(Vec2::new(0.0, 2.0), Vec2::new(24.0, 16.0)), coin.collect()]
}

/// With two waves beside it, so nobody reads it as a zero.
fn telephone() -> Vec<Stroke> {
    let wave = |x: f32, high: f32| vec![Vec2::new(x, 9.0 - high), Vec2::new(x, 9.0 + high)];
    vec![rectangle(Vec2::new(2.0, 0.0), Vec2::new(13.0, 18.0)), wave(19.0, 3.0), wave(24.0, 6.0)]
}

/// The strokes of a whole number, and how wide it is. A debt has a minus sign.
fn number(value: i64, signed: bool) -> (Vec<Stroke>, f32) {
    let digits = value.unsigned_abs().to_string();
    let mut strokes = Vec::new();
    let mut x = 0.0;
    let middle = DIGIT.y / 2.0;
    if value < 0 || (signed && value > 0) {
        strokes.push(vec![Vec2::new(0.0, middle), Vec2::new(DIGIT.x, middle)]);
        if value > 0 {
            let half = DIGIT.x / 2.0;
            strokes.push(vec![Vec2::new(half, middle - half), Vec2::new(half, middle + half)]);
        }
        x += STEP;
    }
    for (at, digit) in digits.chars().enumerate() {
        if at > 0 && (digits.len() - at).is_multiple_of(3) {
            x += THOUSANDS;
        }
        let on_screen =
            |&(across, down): &(f32, f32)| Vec2::new(x, 0.0) + DIGIT * Vec2::new(across, down);
        strokes.extend(strokes_of(digit).iter().map(|line| line.iter().map(on_screen).collect()));
        x += STEP;
    }
    (strokes, x - STEP + DIGIT.x)
}

/// Lines through the corners of a box one wide and one high, from its top left.
fn strokes_of(digit: char) -> &'static [&'static [(f32, f32)]] {
    const HALF: f32 = 0.5;
    match digit {
        '0' => &[&[(0.0, 0.0), (1.0, 0.0), (1.0, 1.0), (0.0, 1.0), (0.0, 0.0)]],
        '1' => &[&[(0.2, 0.2), (0.6, 0.0), (0.6, 1.0)]],
        '2' => &[&[(0.0, 0.0), (1.0, 0.0), (1.0, HALF), (0.0, HALF), (0.0, 1.0), (1.0, 1.0)]],
        '3' => &[&[(0.0, 0.0), (1.0, 0.0), (1.0, 1.0), (0.0, 1.0)], &[(0.2, HALF), (1.0, HALF)]],
        '4' => &[&[(0.0, 0.0), (0.0, HALF), (1.0, HALF)], &[(1.0, 0.0), (1.0, 1.0)]],
        '5' => &[&[(1.0, 0.0), (0.0, 0.0), (0.0, HALF), (1.0, HALF), (1.0, 1.0), (0.0, 1.0)]],
        '6' => &[&[(1.0, 0.0), (0.0, 0.0), (0.0, 1.0), (1.0, 1.0), (1.0, HALF), (0.0, HALF)]],
        '7' => &[&[(0.0, 0.0), (1.0, 0.0), (0.4, 1.0)]],
        '8' => &[
            &[(0.0, 0.0), (1.0, 0.0), (1.0, 1.0), (0.0, 1.0), (0.0, 0.0)],
            &[(0.0, HALF), (1.0, HALF)],
        ],
        '9' => &[&[(1.0, HALF), (0.0, HALF), (0.0, 0.0), (1.0, 0.0), (1.0, 1.0), (0.0, 1.0)]],
        _ => &[],
    }
}

#[cfg(test)]
mod tests {
    use std::collections::HashSet;

    use super::*;

    #[test]
    fn each_digit_looks_different() {
        let looks: HashSet<_> =
            ('0'..='9').map(|digit| format!("{:?}", strokes_of(digit))).collect();
        assert_eq!(looks.len(), 10);
        assert!(('0'..='9').all(|digit| !strokes_of(digit).is_empty()));
    }

    #[test]
    fn a_debt_has_a_sign_and_a_gain_only_when_asked() {
        let strokes = |value, signed| number(value, signed).0.len();
        assert_eq!(strokes(-7, false), strokes(7, false) + 1);
        assert_eq!(strokes(7, true), strokes(7, false) + 2);
        assert_eq!(strokes(0, true), strokes(0, false));
    }

    /// A phone held upright is the narrowest screen.
    #[test]
    fn large_amounts_fit_on_every_phone_and_cover_little_of_it() {
        let wallet = Wallet { cash: 88_888, mobile: -888_888 };
        for screen in [Vec2::new(390.0, 844.0), Vec2::new(568.0, 320.0), Vec2::new(956.0, 440.0)] {
            let strokes = picture(wallet, Some(-88_888), screen.x);
            let points: Vec<_> = strokes.iter().flat_map(|(_, stroke)| stroke).collect();
            let (low, high) = points.iter().fold((Vec2::MAX, Vec2::MIN), |(low, high), point| {
                (low.min(**point), high.max(**point))
            });
            assert!(low.x >= 10.0 && high.x <= screen.x - 10.0, "{low} to {high} on {screen}");
            let size = high - low;
            assert!(size.x * size.y < 0.08 * screen.x * screen.y, "{size} on {screen}");
        }
    }
}
