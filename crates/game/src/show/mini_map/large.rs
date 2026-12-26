//! The map over the whole screen. North is at the top. The player moves it, zooms, and picks a
//! point to ride to, with a finger, the mouse, the keyboard or a gamepad.

use std::collections::BTreeMap;

use benskin_sim::map::Map;
use bevy::{
    ecs::system::SystemParam,
    input::{
        mouse::{AccumulatedMouseScroll, MouseScrollUnit},
        touch::Touches,
    },
    prelude::*,
    ui::UiGlobalTransform,
    window::PrimaryWindow,
};

use super::{
    Found, LARGE_ICON, OnTop,
    country::{Country, north},
    paper,
};
use crate::{ground::Town, on_foot::Player, settings_page::Page};

/// Pixels for each metre when it opens: a few streets around the driver.
const OPENS_AT: f32 = 1.4;
/// From the whole country to one house.
const SCALES: std::ops::RangeInclusive<f32> = 0.08..=5.0;
/// One press on a zoom button: four of them go from a street to the whole country.
const ZOOM_STEP: f32 = 2.0;
/// One notch of a mouse wheel.
const ZOOM_NOTCH: f32 = 1.15;
/// Pixels of a touchpad for the same as one notch.
const NOTCH_PIXELS: f32 = 40.0;
/// How fast keys and sticks move the map, in pixels for each second, and zoom, in times.
const MOVES: f32 = 500.0;
const ZOOMS: f32 = 3.0;
/// A finger that travels less than this, in pixels, taps.
const TAP: f32 = 10.0;
/// A picked point this close to a road is on the road, in metres, so that a driver can reach it.
const BESIDE_A_ROAD: f32 = 30.0;

/// What the large map shows.
#[derive(Resource, Debug, Clone, Copy, PartialEq)]
pub(super) struct Large {
    /// The place in the middle of the screen, in metres.
    pub(super) at: Vec2,
    pub(super) scale: f32,
    /// Whether the player picks with the cross in the middle, without a pointer.
    pub(super) aims: bool,
}

impl Default for Large {
    fn default() -> Self {
        Self { at: Vec2::ZERO, scale: OPENS_AT, aims: false }
    }
}

impl Large {
    /// The place under a point that is this far from the middle of the screen.
    fn place(&self, from_middle: Vec2) -> Vec2 {
        self.at + from_middle / self.scale
    }

    /// Zooms, and moves what was under `from` to `to`.
    fn drag(&mut self, from: Vec2, to: Vec2, times: f32) {
        let held = self.place(from);
        self.scale = (self.scale * times).clamp(*SCALES.start(), *SCALES.end());
        self.at = held - to / self.scale;
    }

    fn stay_on(&mut self, map: &Map) {
        let area = paper::area(map);
        self.stay_in(Rect::from_corners(area.low.into(), area.high.into()));
    }

    fn stay_in(&mut self, reach: Rect) {
        self.at = self.at.clamp(reach.min, reach.max);
    }
}

/// A button of the large map.
#[derive(Component, Debug, Clone, Copy, PartialEq, Eq)]
pub enum Tool {
    /// Shows less, larger.
    Closer,
    /// Shows more, smaller.
    Farther,
    /// Goes back to the driver.
    ToMe,
}

/// The mouse button beside the fingers, which count from 0.
const MOUSE: u64 = u64::MAX;

/// The fingers on the map, and the mouse button.
#[derive(Default)]
pub(super) struct Gesture {
    was_open: bool,
    /// Where each one is, and how far it travelled.
    down: BTreeMap<u64, (Vec2, f32)>,
}

#[derive(SystemParam)]
pub(super) struct Hands<'w, 's> {
    keys: Res<'w, ButtonInput<KeyCode>>,
    buttons: Res<'w, ButtonInput<MouseButton>>,
    scroll: Res<'w, AccumulatedMouseScroll>,
    touches: Res<'w, Touches>,
    pads: Query<'w, 's, &'static Gamepad>,
}

impl Hands<'_, '_> {
    /// Each finger that is on the screen, and the mouse button.
    fn pointers(&self, cursor: Option<Vec2>) -> impl Iterator<Item = (u64, Vec2)> {
        let mouse = cursor.filter(|_| self.buttons.pressed(MouseButton::Left));
        let fingers = self.touches.iter().map(|touch| (touch.id(), touch.position()));
        fingers.chain(mouse.map(|at| (MOUSE, at)))
    }

    fn just_pressed(&self, pointer: u64) -> bool {
        if pointer == MOUSE {
            self.buttons.just_pressed(MouseButton::Left)
        } else {
            self.touches.just_pressed(pointer)
        }
    }

    /// Where the keys and the sticks move the map, and how they zoom.
    fn moves(&self) -> (Vec2, f32) {
        use KeyCode::{
            ArrowDown, ArrowLeft, ArrowRight, ArrowUp, Equal, KeyA, KeyD, KeyS, KeyW, Minus,
            NumpadAdd, NumpadSubtract,
        };
        let axis = |more: &[KeyCode], less: &[KeyCode]| {
            let held = |keys: &[KeyCode]| f32::from(self.keys.any_pressed(keys.iter().copied()));
            held(more) - held(less)
        };
        let mut moves = Vec2::new(
            axis(&[ArrowRight, KeyD], &[ArrowLeft, KeyA]),
            axis(&[ArrowDown, KeyS], &[ArrowUp, KeyW]),
        );
        let mut zooms = axis(&[Equal, NumpadAdd], &[Minus, NumpadSubtract]);
        for pad in &self.pads {
            moves += pad.left_stick() * Vec2::new(1.0, -1.0);
            let trigger = |button| pad.get(button).unwrap_or(0.0);
            zooms += trigger(GamepadButton::RightTrigger2) - trigger(GamepadButton::LeftTrigger2);
        }
        (moves.clamp_length_max(1.0), zooms.clamp(-1.0, 1.0))
    }

    /// Whether the player picks what is under the cross.
    fn picks(&self) -> bool {
        self.keys.just_pressed(KeyCode::Space)
            || self.pads.iter().any(|pad| pad.just_pressed(GamepadButton::South))
    }
}

type Buttons<'a> =
    (Option<&'a Tool>, &'a ComputedNode, &'a UiGlobalTransform, &'a InheritedVisibility);

/// Does what the player asks the large map.
pub(super) fn steer(
    (page, town, country, time): (Res<Page>, Res<Town>, Res<Country>, Res<Time<Real>>),
    hands: Hands,
    window: Single<&Window, With<PrimaryWindow>>,
    player: Player,
    on_top: Query<Buttons, With<OnTop>>,
    (mut large, mut found): (ResMut<Large>, ResMut<Found>),
    mut gesture: Local<Gesture>,
) {
    if !page.shows_map() {
        *gesture = Gesture::default();
        return;
    }
    let driver = player.place().translation.xz();
    if !gesture.was_open {
        *large = Large { at: driver, ..default() };
        // The finger that opened the map is still down. It must not pick a point.
        gesture.was_open = true;
        return;
    }
    let mut next = *large;
    let cursor = window.cursor_position();
    // The map may be turned in the country, and the top of the screen is always the north. So whatever
    // is on the screen turns into the directions of the map.
    let middle = window.size() / 2.0;
    let turn = Vec2::from_angle(Vec2::NEG_Y.angle_to(north(town.0.region)));
    let from_middle = |at: Vec2| turn.rotate(at - middle);

    let mut now = BTreeMap::new();
    for (pointer, at) in hands.pointers(cursor) {
        if hands.just_pressed(pointer) {
            next.aims = false;
            let pixel = at * window.scale_factor();
            let under = on_top.iter().find(|(_, node, place, visible)| {
                visible.get() && node.contains_point(**place, pixel)
            });
            match under {
                Some((Some(Tool::Closer), ..)) => next.drag(Vec2::ZERO, Vec2::ZERO, ZOOM_STEP),
                Some((Some(Tool::Farther), ..)) => {
                    next.drag(Vec2::ZERO, Vec2::ZERO, ZOOM_STEP.recip());
                }
                Some((Some(Tool::ToMe), ..)) => next.at = driver,
                Some((None, ..)) => {}
                None => _ = now.insert(pointer, (at, 0.0)),
            }
        } else if let Some((before, travelled)) = gesture.down.get(&pointer) {
            now.insert(pointer, (at, travelled + at.distance(*before)));
        }
    }
    let stay: Vec<_> = (now.iter())
        .filter_map(|(pointer, (at, _))| Some((gesture.down.get(pointer)?.0, *at)))
        .collect();
    if let Some((from, to, times)) = pinch(&stay) {
        next.drag(from_middle(from), from_middle(to), times);
    }
    if now.len() > 1 {
        // Two fingers zoom. Neither of them taps any more.
        now.values_mut().for_each(|(_, travelled)| *travelled = f32::INFINITY);
    }
    let lifted = gesture.down.iter().filter(|(pointer, _)| !now.contains_key(pointer));
    let taps = lifted.filter(|(_, (_, travelled))| *travelled < TAP);
    let mut picks: Vec<Vec2> = taps.map(|(_, (at, _))| next.place(from_middle(*at))).collect();
    gesture.down = now;

    let notches = match hands.scroll.unit {
        MouseScrollUnit::Line => hands.scroll.delta.y,
        MouseScrollUnit::Pixel => hands.scroll.delta.y / NOTCH_PIXELS,
    };
    if notches != 0.0 {
        let under = cursor.map_or(Vec2::ZERO, from_middle);
        next.drag(under, under, ZOOM_NOTCH.powf(notches));
    }
    let (moves, zooms) = hands.moves();
    if moves != Vec2::ZERO || zooms != 0.0 {
        next.aims = true;
        let step = turn.rotate(moves) * MOVES * time.delta_secs();
        next.drag(step, Vec2::ZERO, ZOOMS.powf(zooms * time.delta_secs()));
    }
    if hands.picks() {
        next.aims = true;
        picks.push(next.at);
    }
    match country.reach() {
        Some(reach) => next.stay_in(reach),
        None => next.stay_on(&town.0),
    }
    large.set_if_neq(next);
    for at in picks {
        pick(&mut found, &town.0, at, LARGE_ICON / next.scale);
    }
}

/// The middle of the pointers before and after they moved, and how much farther apart they are.
fn pinch(moved: &[(Vec2, Vec2)]) -> Option<(Vec2, Vec2, f32)> {
    let count = moved.len() as f32;
    let (from, to) = moved
        .iter()
        .fold((Vec2::ZERO, Vec2::ZERO), |(from, to), (before, after)| (from + before, to + after));
    let (from, to) = (from / count, to / count);
    let (mut before, mut after) = (0.0, 0.0);
    for (one, other) in moved {
        before += one.distance(from);
        after += other.distance(to);
    }
    let times = if before > 1.0 && after > 1.0 { after / before } else { 1.0 };
    (!moved.is_empty()).then_some((from, to, times))
}

/// Picks this point, or takes the picked one away when it is this near, in metres.
fn pick(found: &mut Found, map: &Map, at: Vec2, near: f32) {
    let had = found.0.picked().is_some_and(|picked| Vec2::from(picked).distance(at) < near);
    let on_ground = map.ground.iter().any(|ground| ground.contains(at.x, at.y));
    if had {
        found.0.pick(None);
    } else if on_ground {
        let roads = map.streets.iter().filter(|street| found.0.road(street).is_some());
        let on_roads = roads.map(|street| Vec2::from(street.nearest(at.x, at.y)));
        let nearest = on_roads.min_by(|a, b| a.distance(at).total_cmp(&b.distance(at)));
        let at = nearest.filter(|road| road.distance(at) < BESIDE_A_ROAD).unwrap_or(at);
        found.0.pick(Some(at.into()));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn what_a_finger_holds_stays_under_it() {
        let mut large = Large { at: Vec2::new(5.0, -40.0), scale: 2.0, aims: false };
        let (from, to) = (Vec2::new(100.0, 20.0), Vec2::new(-30.0, 60.0));
        let held = large.place(from);
        large.drag(from, to, 1.5);
        assert!(large.place(to).distance(held) < 1e-3);
        assert_eq!(large.scale, 3.0);
    }

    #[test]
    fn two_fingers_that_part_zoom_and_one_finger_never_does() {
        let (left, right) = (Vec2::new(10.0, 0.0), Vec2::new(30.0, 0.0));
        let apart = pinch(&[(left, left - Vec2::X * 10.0), (right, right + Vec2::X * 10.0)]);
        assert_eq!(apart, Some((Vec2::X * 20.0, Vec2::X * 20.0, 2.0)));
        assert_eq!(pinch(&[(left, right)]), Some((left, right, 1.0)));
        assert_eq!(pinch(&[]), None);
    }

    #[test]
    fn the_map_never_leaves_the_screen_nor_its_scales() {
        let mut large = Large::default();
        large.drag(Vec2::ZERO, Vec2::new(-1e6, 0.0), 1e6);
        large.stay_on(&Map::first(1));
        assert_eq!((large.scale, large.at.x), (*SCALES.end(), 1_214.0));
    }

    #[test]
    fn a_point_beside_a_road_goes_on_it_and_a_second_tap_takes_it_away() {
        let (map, mut found) = (Map::first(1), Found::default());
        pick(&mut found, &map, Vec2::new(12.0, 40.0), 10.0);
        assert_eq!(found.0.picked(), Some((0.0, 40.0)));
        pick(&mut found, &map, Vec2::new(4.0, 44.0), 10.0);
        assert_eq!(found.0.picked(), None);
        pick(&mut found, &map, Vec2::new(-1_000.0, 0.0), 10.0);
        assert_eq!(found.0.picked(), None, "nobody rides there");
    }

    #[test]
    fn the_picked_point_does_not_give_a_shortcut_away() {
        let (map, mut found) = (Map::first(1), Found::default());
        // Beside the quiet street, which this driver never found.
        pick(&mut found, &map, Vec2::new(-118.0, 30.0), 10.0);
        assert_eq!(found.0.picked(), Some((-118.0, 30.0)));
    }
}
