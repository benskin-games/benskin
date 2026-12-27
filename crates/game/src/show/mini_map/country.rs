//! The other maps of the country on the large map: each one lies where it does in the country, and
//! only what the driver has seen of it shows.
//!
//! The game draws a map that he has been to when the large map opens, on another thread, and keeps the
//! drawing until he learns more about that map. Between the maps, `river.rs` draws the great river.

use benskin_sim::{
    country::Laid,
    known::{Known, Seen},
    map::{Area, Days, Map},
    region::{Gate, Region, Texts},
};
use bevy::prelude::*;

use super::{
    Found, Plate, Store,
    drawing::View,
    paper::{self, Look, Paper},
    river::River,
    usual::Shown,
    window::{font, in_the_middle},
};
use crate::{
    ground::Town,
    settings_page::Page,
    street,
    ui::PLATE,
    view::{CHARCOAL, CREAM},
    work::Work,
};

/// Pixels of the drawing of another map for each metre. It is seen from farther than the one where
/// the driver is, and there may be many.
pub(super) const COARSE: f32 = 0.5;
/// The names of the towns show on a map smaller than this, in pixels for each metre. On a larger one
/// they would hide the streets.
const NAMES_UP_TO: f32 = 0.45;
/// A road that he has not taken yet has its sign this far behind the gate, in metres.
const BEHIND: f32 = 60.0;
const NAME: Vec2 = Vec2::new(260.0, 28.0);

/// The country itself, as a map that is not turned.
const WHOLE: Laid = Laid { at: (0.0, 0.0), turn: 0.0 };

/// Another map, as this driver knows it.
struct Drawn {
    region: Region,
    /// What the drawing was made from.
    from: (String, Days),
    look: Look,
    images: [Handle<Image>; 3],
    place: Place,
}

/// What a name or a sign needs to know about a map.
#[derive(Debug, Clone)]
struct Place {
    region: Region,
    area: Area,
    seen: Seen,
    /// The share of its streets that he saw.
    share: f32,
    gates: Vec<Gate>,
}

impl Place {
    fn of(map: &Map, known: &Known) -> Self {
        let area = paper::area(map);
        let seen = Seen::of(area, known);
        let share = seen.share(map);
        Self { region: map.region, area, seen, share, gates: map.gates.clone() }
    }

    /// Its name, and how much of it he saw.
    fn name(&self) -> Option<String> {
        let name = self.region.name()?;
        Some(format!("{name} \u{b7} {}\u{a0}%", (self.share * 100.0).floor()))
    }
}

/// The three pictures of a map, before they are on the graphics card.
struct Pictures([Image; 3], Place);

/// Every map that the driver has been to.
#[derive(Resource, Default)]
pub(super) struct Country {
    here: Option<Place>,
    others: Vec<Drawn>,
    /// The river between the maps.
    pub(super) river: River,
    /// What still has no drawing.
    waits: Vec<(Region, String, Days)>,
    work: Option<((Region, String, Days), Work<Pictures>)>,
}

impl Country {
    /// Whether the driver saw this place on the map where he is.
    pub(super) fn sees(&self, at: Vec2) -> bool {
        self.here.as_ref().is_none_or(|here| here.seen.shows(at.x, at.y))
    }

    /// Whether another map still has no drawing.
    pub(super) fn is_drawing(&self) -> bool {
        self.work.is_some() || !self.waits.is_empty()
    }

    /// Whether he saw this place of the country, on any map.
    pub(super) fn saw(&self, at: (f32, f32)) -> bool {
        let places = self.here.iter().chain(self.others.iter().map(|other| &other.place));
        places.into_iter().any(|place| {
            let (x, z) = place.region.laid().back(at);
            place.seen.shows(x, z)
        })
    }

    /// The part of the country that shows, in the metres of the map where he is.
    pub(super) fn reach(&self) -> Option<Rect> {
        let here = self.here.as_ref()?;
        let laid = here.region.laid();
        let mut reach = Rect::from_corners(here.area.low.into(), here.area.high.into());
        for other in &self.others {
            let Area { low, high } = other.place.area;
            for corner in [low, high, (low.0, high.1), (high.0, low.1)] {
                let corner = laid.back(other.region.laid().out(corner));
                reach = reach.union_point(corner.into());
            }
        }
        for at in self.river.places() {
            reach = reach.union_point(laid.back(at).into());
        }
        Some(reach)
    }

    fn has(&self, region: Region) -> bool {
        self.here.as_ref().is_some_and(|here| here.region == region)
            || self.others.iter().any(|other| other.region == region)
    }

    /// Each name that the large map writes, and where, in the metres of the country. The second kind
    /// marks a road behind a gate that he saw, but never took.
    fn names(&self) -> Vec<Name> {
        let places: Vec<_> =
            self.here.iter().chain(self.others.iter().map(|other| &other.place)).collect();
        let towns = places.iter().filter_map(|place| {
            let at = place.region.laid().out(place.area.middle());
            Some(Name { words: place.name()?, at: at.into(), is_town: true })
        });
        let roads = places.iter().flat_map(|place| {
            let new = place
                .gates
                .iter()
                .filter(|gate| place.seen.shows(gate.at.0, gate.at.1) && !self.has(gate.to));
            new.map(|gate| {
                let behind = Vec2::from(gate.at) - Vec2::from(gate.inwards) * BEHIND;
                let at = place.region.laid().out(behind.into());
                Name { words: "?".into(), at: at.into(), is_town: false }
            })
        });
        towns.chain(roads).collect()
    }
}

/// Words at a place of the country.
#[derive(Component, Debug, Clone, PartialEq)]
pub(super) struct Name {
    words: String,
    at: Vec2,
    is_town: bool,
}

/// The drawing of this other map, or `None` for a part of the river between the maps.
#[derive(Component)]
pub(super) struct OtherMap(Option<Region>);

/// The drawing of the map where the driver is.
pub(super) type OfThisMap<'w, 's> = Single<'w, 's, &'static MaterialNode<Paper>, Without<OtherMap>>;

/// The direction to the north of the country, in the metres of this map.
pub(super) fn north(region: Region) -> Vec2 {
    let turn = -region.laid().turn;
    // Exactly the same on a map that is not turned.
    if turn == 0.0 { Vec2::NEG_Y } else { Vec2::from_angle(turn).rotate(Vec2::NEG_Y) }
}

/// The same view, in the metres of another map, or `None` for those of the country.
fn view_on(view: &View, here: Region, there: impl Into<Option<Region>>) -> View {
    let there = there.into().map_or(WHOLE, Region::laid);
    let at = there.back(here.laid().out(view.at.into()));
    let turn = Vec2::from_angle(here.laid().turn - there.turn);
    View { at: at.into(), ahead: turn.rotate(view.ahead), ..*view }
}

fn draw(region: Region, text: &str, days: Days) -> Pictures {
    let mut map = Map::of(region, street::SEED);
    if days.nights > 0 {
        map = map.after(days);
    }
    let known = Known::from_text(text);
    let place = Place::of(&map, &known);
    let images = [
        paper::draw_at(COARSE, &map, &known),
        paper::ridden(&map, &known),
        paper::uncovered(&place.seen),
    ];
    Pictures(images, place)
}

/// When the large map opens: uncovers what the driver saw here, and asks for the drawings of the
/// other maps that he knows something new about. Whoever opened it before and rides to another map gets
/// the drawing of the last one on the way, so that it is there when the map opens again.
pub(super) fn open(
    (page, town, found, store): (Res<Page>, Res<Town>, Res<Found>, Res<Store>),
    map: OfThisMap,
    (mut papers, mut images): (ResMut<Assets<Paper>>, ResMut<Assets<Image>>),
    mut country: ResMut<Country>,
    mut was_open: Local<bool>,
) {
    let is_open = page.shows_map();
    // This also has to see that the map closes.
    let was_open = std::mem::replace(&mut *was_open, is_open);
    let opens = is_open && !was_open;
    if !opens && !(country.here.is_some() && town.is_changed()) {
        return;
    }
    let here = Place::of(&town.0, &found.0);
    if let Some(mut paper) = papers.get_mut(&map.0) {
        paper.seen = images.add(paper::uncovered(&here.seen));
    }
    country.here = Some(here);

    let texts = Texts::from_text(&store.0.load().unwrap_or_default());
    let days = town.0.days;
    let others: Vec<_> = (Region::ALL.into_iter())
        .filter(|region| *region != town.0.region)
        .map(|region| (region, texts.of(region).to_owned(), days))
        .filter(|(_, text, _)| Known::from_text(text).ridden().len() > 0)
        .collect();
    let is_now = |drawn: &Drawn| {
        others.iter().any(|it| (it.0, &it.1, it.2) == (drawn.region, &drawn.from.0, drawn.from.1))
    };
    country.others.retain(is_now);
    let mut waits = others;
    waits.retain(|it| {
        country.others.iter().all(|other| other.region != it.0)
            && country.work.as_ref().is_none_or(|(now, _)| now != it)
    });
    country.waits = waits;
}

/// Draws the other maps, one after the other. Each one shows as soon as it is ready.
pub(super) fn draw_next(mut images: ResMut<Assets<Image>>, mut country: ResMut<Country>) {
    if country.work.is_none() {
        // Without a change, nobody builds the names again.
        if country.waits.is_empty() {
            return;
        }
        let next = country.waits.remove(0);
        let (region, text, days) = next.clone();
        country.work = Some((next, Work::start(move || draw(region, &text, days))));
        return;
    }
    let is_ready = |it: &mut (_, Work<Pictures>)| it.1.is_ready();
    let Some(((region, text, days), done)) =
        country.bypass_change_detection().work.take_if(is_ready)
    else {
        return;
    };
    let Pictures(pictures, place) = done.finish();
    let is_old = country.here.as_ref().is_some_and(|here| here.region == region)
        || country.waits.iter().any(|it| it.0 == region);
    if is_old {
        return;
    }
    let look = Look { low: place.area.low.into(), size: place.area.size().into(), ..default() };
    let images = pictures.map(|picture| images.add(picture));
    country.others.push(Drawn { region, from: (text, days), look, images, place });
}

type OfTheCountry = Or<(With<OtherMap>, With<Name>)>;

/// Puts the drawings and the names on the plate: under the map where the driver is, and over it.
pub(super) fn build(
    mut commands: Commands,
    assets: Res<AssetServer>,
    country: Res<Country>,
    plate: Single<(Entity, Ref<Plate>)>,
    last: Query<Entity, OfTheCountry>,
    mut papers: ResMut<Assets<Paper>>,
) {
    let (plate, is_new) = (plate.0, plate.1.is_added());
    if !country.is_changed() && !is_new {
        return;
    }
    last.iter().for_each(|old| commands.entity(old).despawn());
    let whole = Node {
        position_type: PositionType::Absolute,
        width: percent(100),
        height: percent(100),
        ..default()
    };
    let maps = country.others.iter().map(|it| (Some(it.region), it.look, &it.images));
    // Each one goes under those before it, so the river is under every map.
    let river = country.river.parts().map(|(look, images)| (None, look, images));
    for (region, look, images) in maps.chain(river) {
        let [sheet, ridden, seen] = images.clone();
        let paper = papers.add(Paper { look, sheet, ridden, seen });
        let map = (OtherMap(region), MaterialNode(paper), whole.clone(), Visibility::Hidden);
        let map = commands.spawn(map).id();
        commands.entity(plate).insert_children(0, &[map]);
    }
    for name in country.names() {
        let around = Node {
            padding: UiRect::axes(px(8), px(1)),
            border_radius: BorderRadius::all(px(6)),
            ..default()
        };
        let words = (Text::new(&name.words), font(&assets, true), TextColor(CREAM));
        commands.entity(plate).with_child((
            name,
            in_the_middle(NAME),
            Visibility::Hidden,
            children![(
                around,
                BackgroundColor(CHARCOAL.with_alpha(PLATE)),
                children![(words, TextLayout::no_wrap())]
            )],
        ));
    }
}

type OfNames = Without<OtherMap>;

/// Moves the other maps and the names with the large map.
pub(super) fn place(
    (town, shown): (Res<Town>, Res<Shown>),
    mut others: Query<(&OtherMap, &MaterialNode<Paper>, &mut Visibility)>,
    mut names: Query<(&Name, &mut UiTransform, &mut Visibility), OfNames>,
    mut papers: ResMut<Assets<Paper>>,
) {
    let view = shown.0.as_ref().filter(|view| !view.round);
    let here = town.0.region;
    for (OtherMap(region), paper, mut visibility) in &mut others {
        let Some(view) = view else {
            visibility.set_if_neq(Visibility::Hidden);
            continue;
        };
        visibility.set_if_neq(Visibility::Inherited);
        let view = view_on(view, here, *region);
        if let Some(look) = papers.get(&paper.0).map(|paper| paper.look)
            && look != view.look(look)
            && let Some(mut paper) = papers.get_mut(&paper.0)
        {
            paper.look = view.look(look);
        }
    }
    for (name, mut place, mut visibility) in &mut names {
        let at = view.filter(|view| !name.is_town || view.scale < NAMES_UP_TO).map(|view| {
            let at = here.laid().back(name.at.into());
            view.place(at.into())
        });
        visibility.set_if_neq(if at.is_some() {
            Visibility::Inherited
        } else {
            Visibility::Hidden
        });
        if let Some(at) = at {
            place.set_if_neq(UiTransform::from_translation(Val2::px(at.x, at.y)));
        }
    }
}

#[cfg(test)]
mod tests;
