//! What the player sees of the driver off the bike, and the buttons that get him off and on
//! and let him mend the bike.

use avian3d::prelude::LinearVelocity;
use bevy::prelude::*;

use crate::{
    bike::Bike,
    busy::{self, Busy, Work},
    knock::Knocked,
    on_foot::{self, OnFoot, Seat},
    parts::Damage,
    settings_page::{Corner, Page, Press, riding},
    ui::PLATE,
    view::{CHARCOAL, CREAM, DRIVER_SIZE},
    walking::{Going, KNEEL, MEND, Model, PAY, StandIn, Standing},
    witnesses::Witnesses,
};

// Sizes are in logical pixels.
pub(crate) const BUTTON: f32 = 60.0;
const ICON: f32 = 48.0;
const SEAT_ICON: f32 = 32.0;
/// Between two buttons.
pub(crate) const GAP: f32 = 12.0;
/// Away from a notch or a rounded corner.
const FROM_THE_SIDE: f32 = 72.0;
/// The middle of the button, from the top of the screen: higher than a resting thumb.
const TOP: f32 = 46.0;

/// How long he takes to go down on one knee, in seconds, as in his model.
const KNEELS_DOWN: f32 = 1.7;

/// One of the two signs of the button.
#[derive(Component)]
struct Sign(Seat);

/// Shows the driver off the bike. It needs `WalkingPlugin` for his model.
pub struct OnFootViewPlugin;

impl Plugin for OnFootViewPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(Update, (dress, show_the_work));
    }
}

/// Shows the buttons. It needs `SettingsPagePlugin`, which reads the presses.
pub struct SeatButtonPlugin;

impl Plugin for SeatButtonPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(Startup, build_the_buttons).add_systems(Update, show_the_buttons);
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

/// His hands do what he is busy with.
fn show_the_work(
    mut commands: Commands,
    walkers: Query<(&Children, Option<&Busy>), With<OnFoot>>,
    models: Query<Option<&Standing>, With<Model>>,
) {
    for (children, busy) in &walkers {
        let gesture = busy.and_then(gesture);
        for child in children {
            let Ok(now) = models.get(*child) else { continue };
            match gesture {
                Some(name) if now.is_none_or(|now| now.0 != name) => {
                    commands.entity(*child).insert(Standing(name));
                }
                None if now.is_some() => {
                    commands.entity(*child).remove::<Standing>();
                }
                _ => {}
            }
        }
    }
}

/// The movement for this moment of his work.
fn gesture(busy: &Busy) -> Option<&'static str> {
    match busy.work {
        Work::Pays => Some(PAY),
        Work::Mends(_) if busy.since < KNEELS_DOWN => Some(KNEEL),
        Work::Mends(_) => Some(MEND),
        Work::Climbs | Work::Lies => None,
    }
}

/// A button in the column of the driver on foot: this far below the first one, and this far to its
/// left.
pub(crate) fn button(press: Press, name: &'static str, down: f32, aside: f32) -> impl Bundle {
    let node = Node {
        position_type: PositionType::Absolute,
        right: px(FROM_THE_SIDE + aside),
        top: percent(TOP),
        width: px(BUTTON),
        height: px(BUTTON),
        margin: UiRect::top(px(down - BUTTON / 2.0)),
        align_items: AlignItems::Center,
        justify_content: JustifyContent::Center,
        border_radius: BorderRadius::all(px(12)),
        ..default()
    };
    let plate = BackgroundColor(CHARCOAL.with_alpha(PLATE));
    (press, Name::new(name), node, plate, Visibility::Hidden)
}

fn build_the_buttons(mut commands: Commands, assets: Res<AssetServer>) {
    let icon = |file: &'static str, size: f32| {
        let node = Node {
            position_type: PositionType::Absolute,
            width: px(size),
            height: px(size),
            ..default()
        };
        (node, ImageNode::new(assets.load(file)))
    };
    let sign = |seat, file| (Sign(seat), Visibility::Hidden, icon(file, SEAT_ICON));
    commands.spawn((
        Press::ChangeSeat,
        Name::new("Get off or on"),
        Corner::Seat.button(),
        Visibility::Hidden,
        children![sign(Seat::GetOff, "icons/get-off.png"), sign(Seat::GetOn, "icons/get-on.png")],
    ));
    commands.spawn((
        button(Press::Mend, "Mend a small part", BUTTON + GAP, 0.0),
        children![icon("icons/map-repair-shop.png", ICON)],
    ));
}

type Off = (&'static Transform, Has<Busy>);

fn show_the_buttons(
    page: Option<Res<Page>>,
    bike: Single<(&Transform, &LinearVelocity, &Damage, Has<Knocked>), With<Bike>>,
    walker: Option<Single<Off, With<OnFoot>>>,
    witnesses: Res<Witnesses>,
    mut buttons: Query<(&Press, &mut Visibility)>,
    mut signs: Query<(&Sign, &mut Visibility), Without<Press>>,
) {
    let (place, velocity, damage, is_knocked) = *bike;
    let (walker, is_busy) = walker.map_or((None, false), |it| (Some(it.0), it.1));
    let free = riding(page) && !is_busy && !is_knocked;
    let seat = on_foot::offer(place, velocity.length(), walker).filter(|_| free);
    // The same key pays the people around the bike first.
    let mends = free && !witnesses.0.wait_for_money();
    let part = walker.and_then(|walker| busy::offer(place, walker, damage.0)).filter(|_| mends);
    let seen = |yes| if yes { Visibility::Inherited } else { Visibility::Hidden };
    for (press, mut visibility) in &mut buttons {
        match press {
            Press::ChangeSeat => visibility.set_if_neq(seen(seat.is_some())),
            Press::Mend => visibility.set_if_neq(seen(part.is_some())),
            _ => continue,
        };
    }
    for (sign, mut visibility) in &mut signs {
        visibility.set_if_neq(seen(seat == Some(sign.0)));
    }
}
