//! What the player sees of the driver off the bike, and the button that gets him off and on.

use avian3d::prelude::LinearVelocity;
use bevy::prelude::*;

use crate::{
    bike::Bike,
    bike_view::Driver,
    on_foot::{self, OnFoot, Seat},
    settings_page::{Page, Press, riding},
    view::{CHARCOAL, CREAM, DRIVER_SIZE},
    walking::{Going, Model, StandIn},
};

// Sizes are in logical pixels.
const BUTTON: f32 = 60.0;
const ICON: f32 = 48.0;
/// Away from a notch or a rounded corner.
const FROM_THE_SIDE: f32 = 72.0;
/// The middle of the button, from the top of the screen: higher than a resting thumb.
const HEIGHT: f32 = 46.0;
const PLATE: f32 = 0.95;

/// One of the two signs of the button.
#[derive(Component)]
struct Sign(Seat);

/// Shows the driver off the bike. It needs `WalkingPlugin` for his model.
pub struct OnFootViewPlugin;

impl Plugin for OnFootViewPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(Update, (dress, leave_the_seat));
    }
}

/// Shows the button. It needs `SettingsPagePlugin`, which reads the presses.
pub struct SeatButtonPlugin;

impl Plugin for SeatButtonPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(Startup, build_the_button).add_systems(Update, show_the_button);
    }
}

/// A box stands in for his model until it is loaded.
fn dress(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    walkers: Query<Entity, Added<OnFoot>>,
) {
    for walker in &walkers {
        let size = DRIVER_SIZE.with_y(on_foot::HEIGHT);
        let feet = Transform::from_xyz(0.0, -on_foot::HEIGHT / 2.0, 0.0);
        commands.entity(walker).insert(Going::default()).with_children(|body| {
            body.spawn((
                StandIn,
                Mesh3d(meshes.add(Cuboid::from_size(size))),
                MeshMaterial3d(materials.add(CREAM)),
            ));
            body.spawn((Model::Driver, feet.with_rotation(Model::Driver.ahead())));
        });
    }
}

/// Nobody sits on the bike while he walks.
fn leave_the_seat(
    walkers: Query<(), With<OnFoot>>,
    mut drivers: Query<&mut Visibility, With<Driver>>,
) {
    let look = if walkers.is_empty() { Visibility::Inherited } else { Visibility::Hidden };
    for mut driver in &mut drivers {
        driver.set_if_neq(look);
    }
}

fn build_the_button(mut commands: Commands, assets: Res<AssetServer>) {
    let sign = |seat, file: &'static str| {
        let node = Node {
            position_type: PositionType::Absolute,
            width: px(ICON),
            height: px(ICON),
            ..default()
        };
        (Sign(seat), node, ImageNode::new(assets.load(file)), Visibility::Hidden)
    };
    commands.spawn((
        Press::ChangeSeat,
        Name::new("Get off or on"),
        Node {
            position_type: PositionType::Absolute,
            right: px(FROM_THE_SIDE),
            top: percent(HEIGHT),
            width: px(BUTTON),
            height: px(BUTTON),
            margin: UiRect::top(px(-BUTTON / 2.0)),
            align_items: AlignItems::Center,
            justify_content: JustifyContent::Center,
            border_radius: BorderRadius::all(px(12)),
            ..default()
        },
        BackgroundColor(CHARCOAL.with_alpha(PLATE)),
        Visibility::Hidden,
        children![sign(Seat::GetOff, "icons/get-off.png"), sign(Seat::GetOn, "icons/get-on.png"),],
    ));
}

fn show_the_button(
    page: Option<Res<Page>>,
    bike: Single<(&Transform, &LinearVelocity), With<Bike>>,
    walker: Option<Single<&Transform, With<OnFoot>>>,
    mut buttons: Query<(&Press, &mut Visibility)>,
    mut signs: Query<(&Sign, &mut Visibility), Without<Press>>,
) {
    let (place, velocity) = *bike;
    let offer = on_foot::offer(place, velocity.length(), walker.as_deref().copied())
        .filter(|_| riding(page));
    let seen = |yes| if yes { Visibility::Inherited } else { Visibility::Hidden };
    for (press, mut visibility) in &mut buttons {
        if *press == Press::ChangeSeat {
            visibility.set_if_neq(seen(offer.is_some()));
        }
    }
    for (sign, mut visibility) in &mut signs {
        visibility.set_if_neq(seen(offer == Some(sign.0)));
    }
}
