//! What a house gets up close and its file does not have: ribs on its sheets, boards under its eaves,
//! frames, glass and sills at its windows, slats on its shutters. The game finds the places by the
//! shape and the colour of the parts, so a new house gets them by itself, and nothing more is
//! downloaded. The light levels only paint them: `dress/painted.rs`.

use bevy::prelude::*;

use super::{Part, Soup, Triangle};
use crate::finish::Stuff;

mod painted;
mod pieces;
mod roof;
pub(super) mod slab;
mod things;
mod windows;

pub(super) use painted::Pane;
use pieces::Pieces;
use slab::Slab;

/// What the windows of a house are closed with.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Panes {
    /// Slats of glass that turn: the "nacos" of most homes.
    Louvres,
    /// Two panes of glass that slide, in a frame of aluminium.
    Sliding,
    /// Nothing but wood, behind the shutters.
    Bare,
}

/// How a house is dressed.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) struct Dress {
    /// Without it, only the roof gets its detail.
    pub(crate) panes: Option<Panes>,
    /// Its painted walls are sheets of steel, like those of a container.
    pub(crate) is_steel: bool,
    /// A small roof of concrete over each window, and holes for the air above the doors.
    pub(crate) is_masonry: bool,
    /// Bars against thieves at the windows that have none.
    pub(crate) has_grilles: bool,
    /// The cloth in front of an open door.
    pub(crate) curtain: Option<[Color; 2]>,
    /// A meter for the electricity, and pipes for the rain.
    pub(crate) has_current: bool,
    /// A dish for the television.
    pub(crate) has_dish: bool,
    /// Air conditioners under some windows upstairs.
    pub(crate) has_coolers: bool,
}

impl Dress {
    /// Only the detail of a roof.
    pub(crate) const ROOF: Self = Self {
        panes: None,
        is_steel: false,
        is_masonry: false,
        has_grilles: false,
        curtain: None,
        has_current: false,
        has_dish: false,
        has_coolers: false,
    };
}

impl Soup {
    /// The same house with the detail that a rider sees from close by.
    pub(crate) fn dressed(&self, dress: Dress) -> Self {
        let parts = self.parts();
        let slabs: Vec<Option<Slab>> = parts.iter().map(Slab::of).collect();
        let middle = self.middle();
        let mut new = Pieces::default();
        let mut kept: Vec<Triangle> = Vec::with_capacity(self.len());
        let boxes: Vec<Slab> = slabs.iter().flatten().copied().collect();
        let sheets: Vec<Slab> = boxes.iter().copied().filter(roof::is_a_sheet).collect();
        let mut folded: Vec<Slab> = Vec::new();
        for (part, slab) in parts.iter().zip(&slabs) {
            match slab {
                Some(slab) if roof::is_a_sheet(slab) => roof::add_ribs(&mut new, slab, &sheets),
                Some(slab)
                    if dress.panes.is_some()
                        && (windows::is_an_old_bar(slab, &boxes, middle)
                            || windows::is_in_the_way(slab, &boxes, middle)) => {}
                _ if is_a_streak(part) => {}
                _ if let Some(sheet) = roof::unfolded(part) => folded.push(sheet),
                Some(slab) => kept.extend(with_its_stuff(part, slab, &slabs, dress)),
                None => {
                    roof::add_edges(&mut new, part);
                    kept.extend(&part.triangles);
                }
            }
        }
        roof::lift_patches(&mut folded);
        for sheet in &folded {
            roof::add_ribs(&mut new, sheet, &folded);
        }
        roof::add_eaves(&mut new, &sheets);
        if let Some(panes) = dress.panes {
            let boxes: Vec<Slab> = boxes
                .iter()
                .filter(|it| !windows::is_in_the_way(it, &boxes, middle))
                .copied()
                .collect();
            let openings = windows::add(&mut new, &boxes, middle, panes, dress);
            things::add(&mut new, &boxes, &openings, dress);
        }
        kept.extend(new.0);
        Self(kept)
    }
}

/// Whether this part is a long pointed stain on a wall. The surface of the wall has softer ones.
fn is_a_streak(part: &Part) -> bool {
    let size = part.size();
    let looks_down = |it: &Triangle| it.cross().normalize_or_zero().y < -0.9;
    part.triangles.len() == 8
        && size.y > 0.5
        && size.xz().max_element() < 0.25
        && !part.triangles.iter().any(looks_down)
}

/// The triangles of a part, which now know what they are made of where its colour alone cannot tell:
/// walls of steel, and walls of boards that lie on each other.
fn with_its_stuff(part: &Part, slab: &Slab, all: &[Option<Slab>], dress: Dress) -> Vec<Triangle> {
    /// How high a board of a wall is, and how long at least, in metres.
    const HEIGHT: std::ops::Range<f32> = 0.18..0.7;
    const LENGTH: f32 = 2.0;
    /// A wall of steel, or one fold of it, is higher than this, in metres.
    const STEEL: f32 = 2.0;
    let (size, middle) = (part.size(), slab.middle);
    let is_the_next = |other: &Slab| {
        let way = other.middle - middle;
        way.xz().length() < 0.05 && (way.y.abs() - size.y).abs() < 0.03
    };
    let is_a_board = slab.is_upright()
        && HEIGHT.contains(&size.y)
        && size.x.min(size.z) > LENGTH
        && !slab.is_grey()
        && !slab.is_earth()
        && all.iter().flatten().any(is_the_next);
    let stuff = if dress.is_steel && slab.is_upright() && size.y > STEEL {
        Stuff::Sheet
    } else if is_a_board {
        Stuff::Boards
    } else {
        Stuff::Plain
    };
    let known = |it: &Triangle| if it.stuff == Stuff::Plain { stuff } else { it.stuff };
    part.triangles.iter().map(|it| Triangle { stuff: known(it), ..*it }).collect()
}

#[cfg(test)]
mod tests;
