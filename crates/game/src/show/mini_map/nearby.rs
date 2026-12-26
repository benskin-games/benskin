//! The signs of the shops and the names of the streets, which exist only where the map shows them.
//!
//! A large town has hundreds of both, and the engine walks over every part of the interface in each
//! frame, also over a hidden one.

use bevy::prelude::*;

use super::{
    Found, StreetName,
    drawing::{View, inside},
    signs::Sign,
    usual::Shown,
    window::{LARGE_ICON, draw_sign, in_the_middle, name_of_a_street},
};
use crate::ground::Town;

/// They come before they are on the map, and stay a little longer: this much of its size away.
const COMES: f32 = 1.2;
const LEAVES: f32 = 1.4;

/// The shops, the bars and the banks of this town, each with its sign while the map shows it.
#[derive(Component)]
pub(super) struct Trades(pub(super) Vec<(Sign, Option<Entity>)>);

impl Trades {
    /// Where they are.
    pub(super) fn places(&self) -> impl Iterator<Item = Vec2> {
        self.0.iter().filter_map(|(sign, _)| match sign {
            Sign::Trade { at, .. } => Some(*at),
            _ => None,
        })
    }
}

/// The names of the streets that the map shows, by the number of the street.
#[derive(Component)]
pub(super) struct Names(pub(super) Vec<Option<Entity>>);

/// Something as large as the map, which holds what comes and goes.
pub(super) fn layer() -> Node {
    Node {
        position_type: PositionType::Absolute,
        width: percent(100),
        height: percent(100),
        ..default()
    }
}

/// Makes the sign of whatever comes onto the map, and removes the one of whatever left it.
pub(super) fn come_and_go(
    mut commands: Commands,
    assets: Res<AssetServer>,
    (shown, town, found): (Res<Shown>, Res<Town>, Res<Found>),
    trades: Single<(Entity, &mut Trades)>,
    names: Single<(Entity, &mut Names), Without<Trades>>,
) {
    let Some(view) = shown.0 else { return };
    let around = |sign: &Option<Entity>| {
        let share = if sign.is_some() { LEAVES } else { COMES };
        View { half: view.half * share, ..view }
    };
    let (layer, mut trades) = trades.into_inner();
    for (sign, made) in &mut trades.bypass_change_detection().0 {
        let Sign::Trade { at, free, .. } = *sign else { continue };
        let wanted = view.has_room(free, sign.share()) && around(made).shows(at, 0.0);
        if wanted == made.is_some() {
            continue;
        }
        *made = match made.take() {
            Some(made) => {
                commands.entity(made).despawn();
                None
            }
            None => {
                let place = in_the_middle(Vec2::splat(LARGE_ICON));
                let new = commands.spawn((*sign, place, Visibility::Hidden, ChildOf(layer)));
                Some(draw_sign(*sign, &assets, LARGE_ICON, new))
            }
        };
    }
    let (layer, mut names) = names.into_inner();
    let names = &mut names.bypass_change_detection().0;
    for (number, (street, made)) in town.0.streets.iter().zip(names).enumerate() {
        let Some(name) = street.name else { continue };
        let on_the_map = || {
            let ends = [street.from, street.to].map(|end| view.place(end.into()));
            inside(ends, around(made).half).is_some() && found.0.road(street).is_some()
        };
        let wanted = view.names() && on_the_map();
        if wanted == made.is_some() {
            continue;
        }
        *made = match made.take() {
            Some(made) => {
                commands.entity(made).despawn();
                None
            }
            None => {
                let name = (StreetName(number), name_of_a_street(name, &assets), ChildOf(layer));
                Some(commands.spawn(name).id())
            }
        };
    }
}

#[cfg(test)]
mod tests {
    use benskin_sim::map::Map;

    use super::*;
    use crate::show::mini_map::signs;

    /// A town with its map open at this place, or the small one around it.
    fn map(at: Vec2, scale: f32, round: bool) -> App {
        let mut app = App::new();
        app.add_plugins((MinimalPlugins, AssetPlugin::default()));
        app.init_asset::<Image>().init_asset::<Font>();
        let town = Map::first(1);
        let trades = signs::trades(&town).into_iter().map(|sign| (sign, None)).collect();
        app.world_mut().spawn(Trades(trades));
        app.world_mut().spawn(Names(vec![None; town.streets.len()]));
        app.insert_resource(Town(town)).init_resource::<Found>();
        let half = Vec2::splat(if round { 56.0 } else { 300.0 });
        app.insert_resource(Shown(Some(View { at, ahead: Vec2::NEG_Y, scale, half, round })));
        app.add_systems(Update, come_and_go);
        app
    }

    fn signs_of(app: &mut App) -> Vec<Sign> {
        app.update();
        let world = app.world_mut();
        world.query::<&Sign>().iter(world).copied().collect()
    }

    fn place(sign: &Sign) -> Vec2 {
        let Sign::Trade { at, .. } = sign else { panic!("{sign:?}") };
        *at
    }

    #[test]
    fn every_sign_that_shows_exists_and_most_others_do_not() {
        for (scale, round) in [(0.5, true), (0.5, false), (2.0, false)] {
            let mut app = map(Vec2::ZERO, scale, round);
            let there = signs_of(&mut app);
            let view = app.world().resource::<Shown>().0.unwrap();
            let all = signs::trades(&app.world().resource::<Town>().0);
            assert!(there.len() < all.len() / 2, "{} of {}", there.len(), all.len());
            for sign in all {
                let Sign::Trade { at, free, .. } = sign else { continue };
                if view.has_room(free, sign.share()) && view.shows(at, 0.0) {
                    assert!(there.contains(&sign), "{sign:?} at {scale}");
                }
            }
        }
    }

    #[test]
    fn a_sign_leaves_with_its_place_and_none_comes_twice() {
        let mut app = map(Vec2::ZERO, 0.5, true);
        let first = signs_of(&mut app);
        assert!(!first.is_empty());
        assert_eq!(signs_of(&mut app).len(), first.len());
        app.world_mut().resource_mut::<Shown>().0.as_mut().unwrap().at = Vec2::splat(9000.0);
        assert!(signs_of(&mut app).is_empty());
        let near = first.iter().map(place).all(|at| at.length() < 56.0 / 0.5 * COMES);
        assert!(near, "{first:?}");
    }

    #[test]
    fn only_a_ridden_street_has_a_name_and_only_on_the_large_map() {
        let mut names = Vec::new();
        for (scale, round) in [(2.0, true), (0.5, false), (2.0, false)] {
            let mut app = map(Vec2::ZERO, scale, round);
            let town = &mut app.world_mut().resource_mut::<Town>().0;
            town.streets.iter_mut().for_each(|street| street.name = Some("Rue"));
            let (town, street) = (town.clone(), town.streets[0]);
            let middle = street.point(street.length() / 2.0, 0.0);
            app.world_mut().resource_mut::<Found>().0.ride(&town, middle.0, middle.1);
            app.world_mut().resource_mut::<Shown>().0.as_mut().unwrap().at = middle.into();
            app.update();
            let world = app.world_mut();
            names.push(world.query::<&StreetName>().iter(world).count());
        }
        assert_eq!(names[..2], [0, 0]);
        assert!(names[2] > 0);
    }
}
