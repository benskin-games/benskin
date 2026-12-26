//! One step of a building: a house of planks becomes one of bricks, a stand becomes a shop, and
//! the other way round.

use super::{
    super::{Building, BuildingKind, Lot, Map, PASSAGE, row::AGAINST},
    Way,
};

/// What a building can be, with its looks: `Building::variant` chooses one of them.
type Stage = &'static [(BuildingKind, u8)];

/// A home, from the poorest to the best: planks, bricks of earth, plaster, a house where the upper
/// floor is not finished, and two floors.
const HOMES: [Stage; 5] = [
    &[(BuildingKind::House, 1), (BuildingKind::House, 2)],
    &[(BuildingKind::House, 3), (BuildingKind::House, 4)],
    &[(BuildingKind::House, 0)],
    &[(BuildingKind::Unfinished, 0), (BuildingKind::Unfinished, 1), (BuildingKind::Unfinished, 2)],
    &[(BuildingKind::TwoStorey, 0), (BuildingKind::TwoStorey, 1), (BuildingKind::TwoStorey, 2)],
];
/// A place that sells: a stand, a kitchen, a shop of planks or in a container, and one with walls.
const TRADE: [Stage; 4] = [
    &[(BuildingKind::Stall, 0), (BuildingKind::Stall, 1)],
    &[(BuildingKind::Kitchen, 0)],
    &[(BuildingKind::Shop, 1), (BuildingKind::Shop, 2)],
    &[(BuildingKind::Shop, 0), (BuildingKind::Shop, 3)],
];
/// Nobody takes one floor of concrete off a house. It decays to a bare frame, and later somebody
/// builds a house of planks on the ground.
const FRAME: Stage = &[(BuildingKind::Unfinished, 0)];

/// How many looks these kinds have.
fn looks(kind: BuildingKind) -> u8 {
    match kind {
        BuildingKind::House => 5,
        BuildingKind::Shop => 4,
        BuildingKind::TwoStorey | BuildingKind::Unfinished => 3,
        BuildingKind::Stall => 2,
        _ => 1,
    }
}

/// What this building can become.
fn next(building: &Building, way: Way) -> Option<Stage> {
    let is = (building.kind, building.variant % looks(building.kind));
    if building.kind == BuildingKind::Unfinished && way == Way::Worse {
        return Some(if FRAME.contains(&is) { HOMES[0] } else { FRAME });
    }
    let ladders: [&[Stage]; 2] = [&HOMES, &TRADE];
    ladders.into_iter().find_map(|ladder| {
        let at = ladder.iter().position(|stage| stage.contains(&is))?;
        let to = if way == Way::Better { Some(at + 1) } else { at.checked_sub(1) };
        ladder.get(to?).copied()
    })
}

/// Whether people take it away when something larger needs its ground.
fn gives_way(kind: BuildingKind) -> bool {
    matches!(kind, BuildingKind::Stall | BuildingKind::Callbox | BuildingKind::YardWall)
}

impl Map {
    /// Changes one building by one step, if there is room for what it becomes.
    pub(super) fn step(
        &self,
        number: usize,
        way: Way,
        buildings: &mut [Building],
        is_gone: &mut [bool],
    ) {
        let old = buildings[number];
        let Some(stage) = next(&old, way) else { return };
        let (kind, look) = stage[usize::from(old.variant) % stage.len()];
        // What stood in front of it goes with it.
        let front = old.kind.front().filter(|_| kind != old.kind).and_then(|front| {
            let near = old.area.grown(1.0);
            let of_it = |it: &Building| it.kind == front && it.area.overlaps(near);
            buildings.iter().position(of_it)
        });
        if kind == old.kind {
            buildings[number].variant = look;
            return;
        }
        let others = || {
            let all = buildings.iter().zip(is_gone.iter()).enumerate();
            all.filter(|(at, (_, gone))| !**gone && *at != number && Some(*at) != front)
                .map(|(at, (it, _))| (at, it))
        };
        let found = places(&old, kind).into_iter().find_map(|area| {
            if !self.is_free_for_a_change(&area) {
                return None;
            }
            let in_the_way: Vec<_> = others().filter(|(_, it)| !leave_a_way(&area, it)).collect();
            in_the_way
                .iter()
                .all(|(_, it)| way == Way::Better && gives_way(it.kind))
                .then(|| (area, in_the_way.iter().map(|it| it.0).collect::<Vec<_>>()))
        });
        if let Some((area, in_the_way)) = found {
            buildings[number] =
                Building { kind, area, height: kind.size().2, variant: look, ..old };
            in_the_way.into_iter().chain(front).for_each(|at| is_gone[at] = true);
        }
    }

    /// Whether the streets, the water and the shortcuts leave this ground free.
    fn is_free_for_a_change(&self, area: &Lot) -> bool {
        self.has_a_lot(area)
            && self.shortcuts.iter().all(|it| {
                !it.free().grown(0.3).overlaps(area) && !it.yard().grown(0.3).overlaps(area)
            })
            && self.waters.leaves(area)
    }
}

/// Where this kind can stand in place of the old building: its front stays in line, and it keeps its
/// left side, its right side or its middle.
fn places(old: &Building, kind: BuildingKind) -> [Lot; 3] {
    let ((width, depth), (new_width, new_depth, _)) = (old.area.size(), kind.size());
    let ((x, z), ahead, towards) = (old.area.middle(), old.area.ahead(), old.towards);
    let (side, back) = ((new_width - width) / 2.0, (depth - new_depth) / 2.0);
    [side, -side, 0.0].map(|along| {
        let middle =
            (x + along * ahead.0 + back * towards.0, z + along * ahead.1 + back * towards.1);
        Lot::around(middle, (new_width / 2.0, new_depth / 2.0), ahead)
    })
}

/// Whether two buildings stand against each other or leave a passage between them. A bike would get
/// caught between them otherwise.
fn leave_a_way(area: &Lot, other: &Building) -> bool {
    // Between two that look different ways, a bike comes out on the wider side.
    let are_nearer =
        |than: f32| other.area.overlaps(area.grown(than)) && other.area.grown(than).overlaps(*area);
    let touches = other.area.overlaps(area.grown(AGAINST.0 / 2.0));
    !are_nearer(PASSAGE) || (other.kind.has_neighbours() && are_nearer(AGAINST.1 + 0.1) && !touches)
}
