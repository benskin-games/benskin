//! Keeps the poles that lie between two starts of the game: a closed street does not open because the
//! player starts again. Each map has its own part of the text.

use std::sync::Arc;

use benskin_sim::{
    fallen_pole::{Down, Fall},
    map::Map,
    region::Texts,
};
use bevy::prelude::*;

use super::{Elsewhere, Fallen, FallenPoles, open_another_game};
use crate::{games::OpenGame, ground::Town, ports::TextStore, travel::GoThere};

/// The least and the most height of a pole in a saved game, in metres.
const HEIGHTS: std::ops::RangeInclusive<f32> = 2.0..=20.0;
/// More poles than this never lie at once: a damaged text cannot fill the map.
const MOST: usize = 64;

#[derive(Resource)]
struct Store(Arc<dyn TextStore>);

/// Brings back the poles of the last start, and saves each change.
pub struct FallenPolesMemoryPlugin {
    store: Arc<dyn TextStore>,
}

impl FallenPolesMemoryPlugin {
    /// The plugin that keeps the poles in `store`.
    pub fn new(store: impl TextStore) -> Self {
        Self { store: Arc::new(store) }
    }
}

impl Plugin for FallenPolesMemoryPlugin {
    fn build(&self, app: &mut App) {
        app.insert_resource(Store(Arc::clone(&self.store)))
            .add_systems(PostStartup, load)
            .add_systems(OpenGame, load.after(open_another_game).after(GoThere))
            .add_systems(Update, save.run_if(resource_exists_and_changed::<FallenPoles>));
    }
}

/// One line for each pole that lies: where it stood, where it points, its height and the nights left.
/// A pole that is paid for stands at the next start.
pub(super) fn to_text(poles: &[Fallen]) -> String {
    let down = poles.iter().filter(|it| it.rises.is_none());
    let line = |it: &Fallen| {
        let Fall { foot: (x, z), towards: (across, along), height, .. } = it.fall;
        format!("pole {x:.2} {z:.2} {across:.4} {along:.4} {height:.2} {}\n", it.down.nights())
    };
    down.map(line).collect()
}

/// Reads the lines that make sense, and skips every other one.
pub(super) fn read(text: &str, map: &Map) -> Vec<Fallen> {
    let read_one = |words: &str| {
        let (place, nights) = words.rsplit_once(' ')?;
        let numbers: Result<Vec<f32>, _> = place.split_whitespace().map(str::parse).collect();
        let &[x, z, across, along, height] = numbers.ok()?.as_slice() else { return None };
        let down = Down::left(nights.trim().parse().ok()?)?;
        let towards = Vec2::new(across, along).try_normalize()?;
        let is_there = x.is_finite() && z.is_finite() && HEIGHTS.contains(&height);
        let fall = Fall::lying(map, (x, z), height, towards.into());
        is_there.then(|| Fallen::lying(fall, down))
    };
    text.lines()
        .filter_map(|line| line.strip_prefix("pole "))
        .filter_map(read_one)
        .take(MOST)
        .collect()
}

/// The same poles after some nights: the company has put up the ones that lay long enough.
pub(super) fn sleep(text: &str, nights: u32) -> String {
    let after = |line: &str| {
        let (place, left) = line.rsplit_once(' ')?;
        let down = Down::left(left.trim().parse().ok()?)?;
        let down = (0..nights).try_fold(down, |down, _| down.sleep())?;
        Some(format!("{place} {}\n", down.nights()))
    };
    text.lines().filter_map(after).collect()
}

fn load(
    store: Res<Store>,
    town: Res<Town>,
    mut poles: ResMut<FallenPoles>,
    mut elsewhere: ResMut<Elsewhere>,
) {
    if let Some(text) = store.0.load() {
        elsewhere.texts = Texts::from_text(&text);
        poles.bypass_change_detection().0 = read(elsewhere.texts.of(town.0.region), &town.0);
    }
}

fn save(
    store: Res<Store>,
    town: Res<Town>,
    poles: Res<FallenPoles>,
    elsewhere: Res<Elsewhere>,
    mut kept: Local<Option<String>>,
) {
    let text = elsewhere.texts.clone().with(town.0.region, &to_text(&poles.0)).to_text();
    // At the start, nothing has changed yet.
    let is_new = kept.as_ref().is_some_and(|kept| *kept != text);
    *kept = Some(text);
    if is_new && let Err(error) = store.0.save(kept.as_deref().unwrap_or_default()) {
        warn!("the fallen poles are not saved: {error}");
    }
}

#[cfg(test)]
mod tests {
    use benskin_sim::map::ObjectKind;

    use super::*;

    fn one(map: &Map) -> Fallen {
        let at = map.objects().into_iter().find(|it| it.kind == ObjectKind::PowerPole).unwrap().at;
        Fallen::lying(Fall::after(map, at, 6.0, (1.0, 0.0), &[]).unwrap(), Down::default())
    }

    #[test]
    fn a_pole_lies_as_before_at_the_next_start() {
        let map = Map::first(21);
        let before = one(&map);
        let after = read(&to_text(std::slice::from_ref(&before)), &map);
        assert_eq!((after.len(), after[0].down), (1, before.down));
        let ends = |it: &Fallen| it.fall.cables().unwrap().concat();
        for (one, other) in ends(&before).into_iter().zip(ends(&after[0])) {
            assert!(Vec2::from(one).distance(other.into()) < 0.1, "{one:?} is now {other:?}");
        }
    }

    #[test]
    fn a_pole_that_is_paid_for_stands_at_the_next_start() {
        let paid = Fallen { rises: Some(1.0), ..one(&Map::first(21)) };
        assert_eq!(to_text(&[paid]), "");
    }

    #[test]
    fn the_nights_pass_on_the_other_maps_too() {
        let text = "pole 1 2 1 0 6 3\npole 5 6 1 0 6 1\nnonsense\n";
        assert_eq!(sleep(text, 1), "pole 1 2 1 0 6 2\n");
        assert_eq!(sleep(text, 3), "");
    }

    #[test]
    fn a_damaged_text_changes_nothing() {
        let map = Map::first(21);
        for text in [
            "",
            "pole",
            "pole 1 2 1 0 6",
            "pole NaN 2 1 0 6 3",
            "pole 1 2 0 0 6 3",
            "pole 1 2 1 0 900 3",
            "pole 1 2 1 0 6 0",
            "pole 1 2 1 0 6 -1",
            "cash 100",
        ] {
            assert!(read(text, &map).is_empty(), "{text}");
        }
        assert_eq!(read(&"pole 1 2 1 0 6 3\n".repeat(1_000), &map).len(), MOST);
    }
}
