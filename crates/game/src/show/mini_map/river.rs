//! The great river on the large map, between what the driver saw: it shows him the way to the next town.
//! `benskin_sim::known::guessed` says which parts of it he knows.

use benskin_sim::{
    country::{Reach, great_river},
    known::{Seen, guessed},
    map::Area,
};
use bevy::prelude::*;

use super::{
    country::{COARSE, Country},
    paper::{self, Look},
};
use crate::work::Work;

/// The drawing goes on this far beside the water, in metres: past the banks that show.
const BESIDE: f32 = 80.0;

/// Which ground a drawing shows, and its three pictures.
type Drawing<T> = (Look, [T; 3]);

/// The parts of the river that he knows, but never saw.
#[derive(Default)]
pub(super) struct River {
    /// The driver may know more since the last guess.
    is_old: bool,
    guessed: Vec<Vec<Reach>>,
    drawn: Vec<Drawing<Handle<Image>>>,
    work: Option<Work<Vec<Drawing<Image>>>>,
}

impl River {
    /// Where it runs, in the metres of the country.
    pub(super) fn places(&self) -> impl Iterator<Item = (f32, f32)> {
        self.guessed.iter().flatten().map(|reach| reach.at)
    }

    pub(super) fn parts(&self) -> impl Iterator<Item = (Look, &[Handle<Image>; 3])> {
        self.drawn.iter().map(|(look, images)| (*look, images))
    }
}

/// `None` for a part without any place.
fn draw(part: &[Reach]) -> Option<Drawing<Image>> {
    let around = |reach: &Reach| {
        let far = reach.half_width + BESIDE;
        Area::around(reach.at, (far, far))
    };
    let area = part.iter().map(around).reduce(Area::with)?;
    let [sheet, ridden] = paper::draw_river(COARSE, &area, part);
    let look = Look { low: area.low.into(), size: area.size().into(), ..default() };
    Some((look, [sheet, ridden, paper::uncovered(&Seen::banks(paper::around(area), part))]))
}

/// When the driver knows more about the country: draws the river again, on another thread. It waits until
/// every map is drawn: before, some of what he saw is missing, and the river would come and go.
pub(super) fn follow(mut images: ResMut<Assets<Image>>, mut country: ResMut<Country>) {
    if country.is_changed() {
        country.bypass_change_detection().river.is_old = true;
    }
    if country.river.is_old && !country.is_drawing() {
        let now = guessed(&great_river(), |at| country.saw(at));
        let river = &mut country.bypass_change_detection().river;
        river.is_old = false;
        if now != river.guessed {
            river.guessed.clone_from(&now);
            river.work =
                Some(Work::start(move || now.iter().filter_map(|part| draw(part)).collect()));
        }
    }
    let work = &mut country.bypass_change_detection().river.work;
    let Some(done) = work.take_if(|work| work.is_ready()) else { return };
    let add = |(look, pictures): Drawing<Image>| (look, pictures.map(|it| images.add(it)));
    country.river.drawn = done.finish().into_iter().map(add).collect();
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_drawing_lies_where_its_part_of_the_river_runs() {
        let part = [100.0, 300.0].map(|x| Reach { at: (x, -50.0), half_width: 5.0 });
        let (look, [sheet, _, seen]) = draw(&part).unwrap();
        assert_eq!((look.low, look.size), (Vec2::new(15.0, -135.0), Vec2::new(370.0, 170.0)));
        assert_eq!((sheet.width(), sheet.height()), (185, 85));
        assert_eq!((seen.width(), seen.height()), (47, 37));
        assert!(draw(&[]).is_none());
    }
}
