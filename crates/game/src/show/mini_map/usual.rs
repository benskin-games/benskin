//! The normal way of a client, as a line on the map, and what they pay for it. The price counts this
//! way, so a player who finds a shorter one earns more.

use benskin_sim::bike_kind::MOST_SEATS;
use bevy::prelude::*;

use super::{
    drawing::{View, inside},
    signs::Sign,
    window::{font, in_the_middle},
};
use crate::{
    bargain::Agreed,
    money_plate::number,
    on_foot::Player,
    second_client::{Asks, Seat},
    ui::PLATE,
    view::{BIKE_RED, CHARCOAL, CREAM},
};

// Sizes are in logical pixels.
/// How wide the line is on the small map and on the large one.
const WIDE: [f32; 2] = [3.0, 5.0];
/// Between the middle of a sign and the price under it.
const UNDER: f32 = 32.0;
const PRICE: Vec2 = Vec2::new(120.0, 24.0);

/// What the map shows now, or nothing while it is hidden.
#[derive(Resource, Debug, Default)]
pub(super) struct Shown(pub(super) Option<View>);

/// Holds the pieces of the line, under every sign.
#[derive(Component)]
pub(super) struct Line;

/// One straight piece of the line. It is a square of one pixel until it is stretched.
#[derive(Component)]
pub(super) struct Piece;

/// The price under this sign, on the large map.
#[derive(Component)]
pub(super) struct PriceOf(Sign);

/// The line goes on the map before the signs do.
pub(super) fn build_line(plate: &mut ChildSpawnerCommands) {
    plate.spawn((Line, in_the_middle(Vec2::ONE), Visibility::Inherited));
}

pub(super) fn build_prices(plate: &mut ChildSpawnerCommands, assets: &AssetServer) {
    for sign in (0..MOST_SEATS).map(Sign::Destination).chain([Sign::Asked]) {
        let around = Node {
            padding: UiRect::axes(px(5), px(0)),
            border_radius: BorderRadius::all(px(4)),
            ..default()
        };
        plate.spawn((
            PriceOf(sign),
            in_the_middle(PRICE),
            Visibility::Hidden,
            children![(
                around,
                BackgroundColor(CHARCOAL.with_alpha(PLATE)),
                children![(
                    Text::default(),
                    font(assets, false),
                    TextColor(CREAM),
                    TextLayout::no_wrap()
                )]
            )],
        ));
    }
}

/// A price as the player reads it.
pub(crate) fn price(agreed: &Agreed) -> String {
    format!("{}\u{a0}FCFA", number(agreed.fare().price))
}

type Waits = (&'static Asks, &'static Agreed, &'static Transform);

/// Whoever waves nearest to the driver.
fn nearest<'a>(
    asking: &'a Query<Waits>,
    driver: Vec2,
) -> Option<(&'a Asks, &'a Agreed, &'a Transform)> {
    let away = |place: &Transform| place.translation.xz().distance(driver);
    asking.iter().min_by(|a, b| away(a.2).total_cmp(&away(b.2)))
}

/// Draws the way of each client on the bike. While it is empty, of the nearest one who waves.
pub(super) fn draw_line(
    mut commands: Commands,
    shown: Res<Shown>,
    (player, seated, asking): (Player, Query<&Agreed, With<Seat>>, Query<Waits>),
    line: Single<Entity, With<Line>>,
    mut pieces: Query<(&mut UiTransform, &mut Visibility), With<Piece>>,
) {
    let Some(view) = &shown.0 else { return };
    let driver = player.place().translation.xz();
    let asked = nearest(&asking, driver).filter(|_| seated.is_empty()).map(|(_, agreed, _)| agreed);
    let wide = if view.round { WIDE[0] } else { WIDE[1] };
    let ways = seated.iter().chain(asked).flat_map(|agreed| agreed.line().windows(2));
    let mut stretched = ways.filter_map(|ends| {
        let (from, to) = on_the_map(view, [ends[0], ends[1]].map(|end| view.place(end)))?;
        let middle = from.midpoint(to);
        // A little longer, so that two pieces meet without a gap.
        let scale = Vec2::new(from.distance(to) + wide / 2.0, wide);
        let rotation = Rot2::radians((to - from).to_angle());
        Some(UiTransform { translation: Val2::px(middle.x, middle.y), scale, rotation })
    });
    for (mut place, mut visibility) in &mut pieces {
        let next = stretched.next();
        let seen = if next.is_some() { Visibility::Inherited } else { Visibility::Hidden };
        visibility.set_if_neq(seen);
        if let Some(next) = next {
            place.set_if_neq(next);
        }
    }
    for place in stretched {
        let node = (Piece, in_the_middle(Vec2::ONE), BackgroundColor(BIKE_RED));
        commands.entity(*line).with_child((node, place, Visibility::Inherited));
    }
}

/// The part of a piece that the map shows. A round map has no edge that cuts it.
fn on_the_map(view: &View, [from, to]: [Vec2; 2]) -> Option<(Vec2, Vec2)> {
    if view.round { inside_circle([from, to], view.half.x) } else { inside([from, to], view.half) }
}

/// The part of a line inside a circle around zero.
fn inside_circle([from, to]: [Vec2; 2], radius: f32) -> Option<(Vec2, Vec2)> {
    let length = from.distance(to);
    let along = (to - from).try_normalize()?;
    let nearest = -from.dot(along);
    let half = (radius.powi(2) - (from + along * nearest).length_squared()).max(0.0).sqrt();
    let (start, end) = ((nearest - half).max(0.0), (nearest + half).min(length));
    (start < end).then(|| (from + along * start, from + along * end))
}

/// Writes the prices under the signs of the large map.
pub(super) fn draw_prices(
    shown: Res<Shown>,
    (player, seated, asking): (Player, Query<(&Agreed, &Seat)>, Query<Waits>),
    signs: Query<(&Sign, &UiTransform, &Visibility), Without<PriceOf>>,
    mut prices: Query<(Entity, &PriceOf, &mut UiTransform, &mut Visibility)>,
    children: Query<&Children>,
    mut texts: Query<&mut Text>,
) {
    let large = shown.0.as_ref().is_some_and(|view| !view.round);
    let driver = player.place().translation.xz();
    for (entity, PriceOf(sign), mut place, mut visibility) in &mut prices {
        let agreed = match sign {
            _ if !large => None,
            Sign::Destination(turn) => {
                seated.iter().find(|(_, seat)| seat.turn() == *turn).map(|(agreed, _)| agreed)
            }
            _ => nearest(&asking, driver).map(|(_, agreed, _)| agreed),
        };
        let at =
            signs.iter().find(|(other, _, seen)| *other == sign && **seen != Visibility::Hidden);
        let (Some(agreed), Some((_, at, _))) = (agreed, at) else {
            visibility.set_if_neq(Visibility::Hidden);
            continue;
        };
        visibility.set_if_neq(Visibility::Inherited);
        let (Val::Px(x), Val::Px(y)) = (at.translation.x, at.translation.y) else { continue };
        place.set_if_neq(UiTransform::from_translation(Val2::px(x, y + UNDER)));
        for child in children.iter_descendants(entity) {
            if let Ok(mut text) = texts.get_mut(child) {
                text.set_if_neq(Text(price(agreed)));
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_round_map_shows_the_part_of_a_line_inside_its_circle() {
        let line = |from: (f32, f32), to: (f32, f32)| inside_circle([from.into(), to.into()], 5.0);
        let part = line((-10.0, 3.0), (10.0, 3.0)).unwrap();
        assert!(part.0.distance(Vec2::new(-4.0, 3.0)) < 1e-4, "{part:?}");
        assert!(part.1.distance(Vec2::new(4.0, 3.0)) < 1e-4, "{part:?}");
        let whole = line((-1.0, 0.0), (1.0, 0.0)).unwrap();
        assert!(whole.0.distance(Vec2::NEG_X) < 1e-4 && whole.1.distance(Vec2::X) < 1e-4);
        assert_eq!(line((-10.0, 6.0), (10.0, 6.0)), None);
        assert_eq!(line((6.0, 0.0), (10.0, 0.0)), None);
        assert_eq!(line((1.0, 1.0), (1.0, 1.0)), None);
    }
}
