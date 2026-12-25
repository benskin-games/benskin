//! Keeps how the owners of the yards feel about the player between two starts of the game.

use std::sync::Arc;

use benskin_sim::{region::Texts, shortcut::Temper};
use bevy::prelude::*;

use super::{Yard, Yards, find};
use crate::{
    games::OpenGame,
    ground::Town,
    ports::TextStore,
    travel::{GoThere, MapStage, OnEachMap},
};

#[derive(Resource)]
struct Store(Arc<dyn TextStore>);

/// Brings back the tempers of the last start, and saves each change.
pub struct YardsMemoryPlugin {
    store: Arc<dyn TextStore>,
}

impl YardsMemoryPlugin {
    /// The plugin that keeps the tempers in `store`.
    pub fn new(store: impl TextStore) -> Self {
        Self { store: Arc::new(store) }
    }
}

impl Plugin for YardsMemoryPlugin {
    fn build(&self, app: &mut App) {
        app.insert_resource(Store(Arc::clone(&self.store)))
            .on_each_map(MapStage::After, || load.after(find))
            .add_systems(OpenGame, load.after(GoThere))
            .add_systems(Update, save.run_if(resource_exists_and_changed::<Yards>));
    }
}

/// A yard keeps its name when another one comes on the map: it is the place where it starts.
fn name(yard: &Yard) -> [i32; 2] {
    let (x, z) = yard.place.from;
    [x.round() as i32, z.round() as i32]
}

/// One line for each owner who remembers something.
fn to_text(yards: &[Yard]) -> String {
    let angry = yards.iter().filter(|yard| yard.temper != Temper::default());
    let line = |yard: &Yard| {
        let ([x, z], [lost, warned, closed, times]) = (name(yard), yard.temper.to_numbers());
        format!("yard {x} {z} {lost} {warned} {closed} {times}\n")
    };
    angry.map(line).collect()
}

/// Reads the lines of the yards that are still there, and skips every other one.
fn read(text: &str, yards: &mut [Yard]) {
    for words in text.lines().filter_map(|line| line.strip_prefix("yard ")) {
        let numbers: Result<Vec<i32>, _> = words.split_whitespace().map(str::parse).collect();
        let Ok(&[x, z, ref temper @ ..]) = numbers.as_deref() else { continue };
        let temper: Vec<_> = temper.iter().filter_map(|it| u8::try_from(*it).ok()).collect();
        let Ok(temper) = <[u8; 4]>::try_from(temper) else { continue };
        if let Some(yard) = yards.iter_mut().find(|yard| name(yard) == [x, z]) {
            yard.temper = Temper::from_numbers(temper);
        }
    }
}

fn load(store: Res<Store>, town: Res<Town>, mut yards: ResMut<Yards>) {
    let yards = &mut yards.bypass_change_detection().0;
    yards.iter_mut().for_each(|yard| yard.temper = Temper::default());
    let texts = Texts::from_text(&store.0.load().unwrap_or_default());
    read(texts.of(town.0.region), yards);
}

fn save(
    store: Res<Store>,
    (yards, town): (Res<Yards>, Res<Town>),
    mut kept: Local<Option<String>>,
) {
    let text = to_text(&yards.0);
    // At the start, nothing has changed yet.
    let is_new = kept.as_ref().is_some_and(|kept| *kept != text);
    if is_new {
        // The owners on the other maps remember the player too.
        let all = Texts::from_text(&store.0.load().unwrap_or_default());
        if let Err(error) = store.0.save(&all.with(town.0.region, &text).to_text()) {
            warn!("the tempers of the owners are not saved: {error}");
        }
    }
    *kept = Some(text);
}

#[cfg(test)]
mod tests {
    use benskin_sim::map::Map;

    use super::*;

    fn yards() -> Vec<Yard> {
        Map::first(21).shortcuts.into_iter().map(Yard::new).collect()
    }

    #[test]
    fn an_owner_remembers_the_player_and_the_others_do_not() {
        let mut before = yards();
        let patience = before[1].place.patience;
        (0..=patience).for_each(|_| _ = before[1].temper.pass(patience, 0));
        let text = to_text(&before);
        assert_eq!(text.lines().count(), 1);
        let mut after = yards();
        read(&text, &mut after);
        let tempers = |yards: &[Yard]| yards.iter().map(|it| it.temper).collect::<Vec<_>>();
        assert_eq!(tempers(&after), tempers(&before));
        assert!(after[1].temper.barrier().is_some());
    }

    #[test]
    fn a_damaged_text_changes_nothing() {
        let [x, z] = name(&yards()[0]);
        for text in ["", "yard", "yard 1 2 3", "yard 0 0 a b c d", "cash 100"] {
            let mut yards = yards();
            read(text, &mut yards);
            assert_eq!(to_text(&yards), "", "{text}");
        }
        let mut yards = yards();
        read(&format!("yard {x} {z} 300 1 1 1\nyard {x} {z} -1 1 1 1"), &mut yards);
        assert_eq!(to_text(&yards), "");
    }
}
