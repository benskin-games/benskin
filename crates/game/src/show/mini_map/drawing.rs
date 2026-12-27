//! What the small map shows: signs, names and the way.

use bevy::{prelude::*, window::PrimaryWindow};

use super::{
    Aim, Found, Says, StreetName,
    country::{Country, OfThisMap, north},
    large::Large,
    paper::{Look, Paper},
    signs::Sign,
    usual::Shown,
    window::{EDGE, LARGE_ICON, MOST_VISITED, NAME, small_map},
};
use crate::{
    bike::Bike,
    bike_motion::OnStand,
    dashboard::Dashboard,
    ground::Town,
    on_foot::Player,
    rides::GoesTo,
    second_client::{Asks, Seat},
    settings::Spoken,
    settings_page::Page,
    theft::KnownPlaces,
};

/// How many pixels a metre takes on the small map.
const SMALL_SCALE: f32 = 0.5;
pub(super) const SMALL_ICON: f32 = 22.0;
/// Two signs keep this much of their size between their middles.
const APART: f32 = 1.2;
/// The width of one letter of a name, on average.
const LETTER: f32 = 9.5;
/// From farther than this, in pixels for each metre, the small signs would cover the towns.
const SIGNS_FROM: f32 = 0.3;
/// The names show on a map larger than this, in pixels for each metre.
const NAMES_FROM: f32 = 0.8;

/// What a map shows: the place in its middle, what is at its top, and how much fits.
#[derive(Debug, Clone, Copy)]
pub(super) struct View {
    pub(super) at: Vec2,
    pub(super) ahead: Vec2,
    pub(super) scale: f32,
    /// From the middle of the map to its edges.
    pub(super) half: Vec2,
    /// Whether the map is a circle, and has no corners.
    pub(super) round: bool,
}

impl View {
    /// To the right on the map.
    pub(super) fn right(&self) -> Vec2 {
        Vec2::new(-self.ahead.y, self.ahead.x)
    }

    /// Where a place is on the map, from its middle.
    pub(super) fn place(&self, at: Vec2) -> Vec2 {
        let away = (at - self.at) * self.scale;
        Vec2::new(away.dot(self.right()), -away.dot(self.ahead))
    }

    /// The same place, or the nearest one on the map when a sign of this size would leave it.
    pub(super) fn held(&self, at: Vec2, size: f32) -> Vec2 {
        let half = (self.half - size / 2.0).max(Vec2::ZERO);
        let place = self.place(at);
        if self.round { place.clamp_length_max(half.x) } else { place.clamp(-half, half) }
    }

    /// Whether a sign of this size is on the map: all of it on a round one, which cannot cut it
    /// at its edge, and a part of it on any other.
    pub(super) fn shows(&self, at: Vec2, size: f32) -> bool {
        let place = self.place(at);
        if self.round {
            place.length() <= self.half.x - size / 2.0
        } else {
            place.abs().cmple(self.half + size / 2.0).all()
        }
    }

    /// How large the signs are.
    fn icon(&self) -> f32 {
        // A larger small map shows the same places, larger.
        if self.round { SMALL_ICON * self.scale / SMALL_SCALE } else { LARGE_ICON }
    }

    /// Whether a sign that takes this share of an icon has room in so many metres.
    pub(super) fn has_room(&self, free: f32, share: f32) -> bool {
        (self.round || self.scale > SIGNS_FROM) && free * self.scale > self.icon() * share * APART
    }

    /// Whether streets have names: a small map has no room for them, nor has a road seen from far.
    pub(super) fn names(&self) -> bool {
        !self.round && self.scale > NAMES_FROM
    }

    /// The part of the drawing that shows.
    pub(super) fn look(&self, drawing: Look) -> Look {
        let metres = 2.0 * self.half / self.scale;
        Look {
            at: self.at,
            across: self.right() * metres.x,
            down: -self.ahead * metres.y,
            round: f32::from(self.round),
            ..drawing
        }
    }
}

type OnTheMap = (&'static mut UiTransform, &'static mut Visibility);

/// The streets, where the driver lives, and what he saw.
type Known<'w> = (Res<'w, Town>, Option<Res<'w, KnownPlaces>>, Option<Res<'w, Country>>);

type OfNames = (Without<Sign>, Without<Aim>);

/// Where the streets meet, once a name needs it.
type Crossings = Option<Vec<(f32, f32)>>;

/// The bike that waits for a driver on foot. A thief who rides off leaves none: the driver then sits
/// on another one.
type Parked<'w, 's> = Option<Single<'w, 's, &'static Transform, (With<Bike>, With<OnStand>)>>;

/// Where a client on the bike goes, and which one it is.
type Rides = (&'static GoesTo, &'static Seat);

/// Where someone who waves wants to go, and where they are.
type Waits = (&'static Asks, &'static Transform);

/// Moves the map under the driver, and the signs with it.
pub(super) fn draw(
    (page, (town, places, country), found, dashboard): (
        Res<Page>,
        Known,
        Res<Found>,
        Res<Dashboard>,
    ),
    (large, window): (Res<Large>, Single<&Window, With<PrimaryWindow>>),
    (player, parked, clients, asking): (Player, Parked, Query<Rides>, Query<Waits>),
    (map, mut papers, mut shown): (OfThisMap, ResMut<Assets<Paper>>, ResMut<Shown>),
    mut signs: Query<(&Sign, OnTheMap)>,
    (mut names, mut crossings): (Query<(&StreetName, OnTheMap), OfNames>, Local<Crossings>),
    mut aim: Query<&mut Visibility, (With<Aim>, Without<Sign>)>,
) {
    shown.0 = None;
    let whole = page.shows_map();
    if town.is_changed() {
        *crossings = None;
    }
    if page.is_open() && !page.previews()
        || page.asks_first()
        || page.shows_counter()
        || page.shows_bar()
        || page.takes_pictures()
        || !(whole || dashboard.map)
    {
        return;
    }
    let ahead = player.ahead();
    let driver = player.place().translation.xz();
    let view = if whole {
        let half = window.size() / 2.0;
        View { at: large.at, ahead: north(town.0.region), scale: large.scale, half, round: false }
    } else {
        // A larger map shows the same places, larger.
        let size = dashboard.map_size;
        let half = small_map(window.size(), None, size).size() / 2.0 - EDGE;
        let scale = SMALL_SCALE * size.share();
        View { at: driver, ahead, scale, half, round: true }
    };
    let icon = view.icon();
    shown.0 = Some(view);
    if let Some(look) = papers.get(&map.0).map(|paper| paper.look)
        && look != view.look(look)
        && let Some(mut paper) = papers.get_mut(&map.0)
    {
        paper.look = view.look(look);
    }

    let seen = |yes| if yes { Visibility::Inherited } else { Visibility::Hidden };
    // The large map says nothing about places that he never saw, but for those that he needs.
    let saw = |at: Vec2| {
        !whole || view.scale > SIGNS_FROM && country.as_ref().is_none_or(|it| it.sees(at))
    };
    let visited: Vec<Vec2> = found.0.visited().map(Vec2::from).collect();
    let rooms = places.as_ref().map(|places| places.0.rooms()).unwrap_or_default();
    let nearest = nearest(visited, view.at);
    let mut shops: Vec<Vec2> = town.0.repair_shops().map(Vec2::from).collect();
    shops.sort_by(|one, other| one.distance(driver).total_cmp(&other.distance(driver)));
    for (sign, (mut place, mut visibility)) in &mut signs {
        let size = icon * sign.share();
        let at = match *sign {
            Sign::Trade { at, free, .. } => {
                Some(at).filter(|at| view.has_room(free, sign.share()) && saw(*at))
            }
            Sign::Visited(number) => nearest.get(number).copied().filter(|at| saw(*at)),
            Sign::Room(number) => {
                rooms.get(number).map(|room| room.middle().into()).filter(|at| saw(*at))
            }
            Sign::Counter => town.0.kiosk.map(Vec2::from),
            Sign::Home => {
                let home = places.as_ref().and_then(|places| places.0.home());
                home.map(|home| Vec2::from(home.middle()))
            }
            Sign::Washer(at) => Some(at).filter(|at| saw(*at)),
            // He needs the nearest one, even where he never was.
            Sign::RepairShop(number) => {
                shops.get(number).copied().filter(|at| number == 0 || saw(*at))
            }
            Sign::Destination(turn) => {
                clients.iter().find(|(_, seat)| seat.turn() == turn).map(|(to, _)| to.0)
            }
            Sign::Asked => {
                let away = |place: &Transform| place.translation.xz().distance(driver);
                let nearest = asking.iter().min_by(|a, b| away(a.1).total_cmp(&away(b.1)));
                nearest.map(|(asks, _)| asks.0)
            }
            Sign::Picked => found.0.picked().map(Vec2::from),
            Sign::Bike => parked.as_ref().map(|bike| bike.translation.xz()),
            Sign::Driver => Some(driver),
        };
        let at = at.filter(|at| sign.waits_at_the_edge() || view.shows(*at, size));
        visibility.set_if_neq(seen(at.is_some()));
        let Some(at) = at else { continue };
        let mut middle =
            if sign.waits_at_the_edge() { view.held(at, size) } else { view.place(at) };
        if matches!(sign, Sign::Visited(_)) {
            // Beside the sign of the place, and not over it.
            middle += icon * 0.25;
        }
        let turn = match sign {
            Sign::Driver => Vec2::NEG_Y.angle_to(view.place(view.at + ahead)),
            _ => 0.0,
        };
        place.set_if_neq(UiTransform {
            translation: Val2::px(middle.x, middle.y),
            scale: Vec2::splat(size / LARGE_ICON),
            rotation: Rot2::radians(turn),
        });
    }
    for (StreetName(number), (mut place, mut visibility)) in &mut names {
        let street = town.0.streets.get(*number);
        let street = street.filter(|street| view.names() && found.0.road(street).is_some());
        let at = street.and_then(|street| {
            let ends = [street.from, street.to].map(|end| view.place(Vec2::from(end)));
            let crossings = crossings.get_or_insert_with(|| town.0.crossings()).iter();
            let crossings = crossings.filter(|at| street.passes(**at)).copied().map(Vec2::from);
            let busy: Vec<Vec2> = crossings.chain([driver]).map(|at| view.place(at)).collect();
            let letters = street.name?.chars().count() as f32;
            // The plates at the top and at the bottom would hide a name there.
            let clear = view.half * Vec2::new(1.0, 0.75);
            name_place(inside(ends, clear)?, letters * LETTER + NAME.y, &busy)
        });
        visibility.set_if_neq(seen(at.is_some()));
        let (Some(at), Some(street)) = (at, street) else { continue };
        let turn = upright(Vec2::from(street.ahead()));
        place.set_if_neq(UiTransform {
            translation: Val2::px(at.x, at.y),
            rotation: Rot2::radians(turn),
            ..default()
        });
    }
    for mut visibility in &mut aim {
        visibility.set_if_neq(seen(whole && large.aims));
    }
}

/// How far to turn words so that they follow a road, and nobody reads them upside down.
pub(super) fn upright(along: Vec2) -> f32 {
    let along = if along.x > 1e-3 || along.x > -1e-3 && along.y < 0.0 { along } else { -along };
    along.to_angle()
}

/// Where the name of a street has room on the part of the street that shows: clear of what is
/// busy, when it can be.
pub(super) fn name_place((from, to): (Vec2, Vec2), room: f32, busy: &[Vec2]) -> Option<Vec2> {
    let length = from.distance(to);
    // On a short piece, the name would hide the whole street.
    if length < room * 1.25 {
        return None;
    }
    let edge = room / 2.0 / length;
    let shares = [0.25, 0.7, 0.4, 0.55, 0.85, 0.15].map(|share: f32| share.clamp(edge, 1.0 - edge));
    let mut places = shares.into_iter().map(|share| from.lerp(to, share));
    let first = places.clone().next();
    places.find(|at| busy.iter().all(|busy| busy.distance(*at) > room / 2.0)).or(first)
}

/// The visited places that show: the nearest ones when there are too many.
pub(super) fn nearest(mut places: Vec<Vec2>, at: Vec2) -> Vec<Vec2> {
    if places.len() > MOST_VISITED {
        places.sort_by(|a, b| a.distance(at).total_cmp(&b.distance(at)));
        places.truncate(MOST_VISITED);
    }
    places
}

/// The part of a line inside a box around zero.
pub(super) fn inside([from, to]: [Vec2; 2], half: Vec2) -> Option<(Vec2, Vec2)> {
    let along = to - from;
    let (mut start, mut end) = (0.0_f32, 1.0_f32);
    for axis in 0..2 {
        if along[axis].abs() < 1e-6 {
            if from[axis].abs() > half[axis] {
                return None;
            }
            continue;
        }
        let one = (-half[axis] - from[axis]) / along[axis];
        let other = (half[axis] - from[axis]) / along[axis];
        start = start.max(one.min(other));
        end = end.min(one.max(other));
    }
    (start < end).then(|| (from + along * start, from + along * end))
}

pub(super) fn write(spoken: Res<Spoken>, mut texts: Query<(&Says, &mut Text)>) {
    if !spoken.is_changed() {
        return;
    }
    for (says, mut text) in &mut texts {
        text.0 = says.words(&spoken).into();
    }
}
