//! The port, in the south-east: containers, trucks that wait for the customs, and a bit of beach.

use super::{Point, Standing, moved::Moved};
use crate::map::BuildingKind::{
    self, ContainerLifter, Containers, CustomsHouse, Forklift, Logs, OpenContainer, PortGate,
    PortGoods, PortTruck, QuayCrane, YardCrane,
};
#[cfg(test)]
use crate::map::{Area, Lot};

/// Which way something looks.
const NORTH: (f32, f32) = (0.0, -1.0);
const SOUTH: (f32, f32) = (0.0, 1.0);
const EAST: (f32, f32) = (1.0, 0.0);
const WEST: (f32, f32) = (-1.0, 0.0);

/// The trucks that wait at the gate, the customs and the yard behind them, beside a street to the east at
/// `z` 440. Between the rows, a truck gets through, and so does a bike.
const YARD: [Standing; 27] = [
    // The trucks wait on the right of the road. They have come from the crossroads.
    it(PortTruck, (1106.0, 430.4), SOUTH),
    it(PortTruck, (1089.0, 430.4), SOUTH),
    it(PortTruck, (1072.0, 430.4), SOUTH),
    it(PortTruck, (1055.0, 430.4), SOUTH),
    it(PortTruck, (1038.0, 430.4), SOUTH),
    it(Containers, (1073.6, 421.0), SOUTH),
    it(Containers, (1058.4, 421.0), SOUTH),
    it(Containers, (1043.2, 421.0), SOUTH),
    it(PortGate, (1070.0, 453.8), NORTH),
    it(CustomsHouse, (1042.0, 454.1), NORTH),
    // The yard. The lane from the open side of the gate stays free, down to its end.
    it(Containers, (1036.0, 476.0), SOUTH),
    it(Containers, (1051.2, 476.0), SOUTH),
    it(Containers, (1036.0, 491.0), NORTH),
    it(Containers, (1051.2, 491.0), SOUTH),
    it(Containers, (1036.0, 506.0), SOUTH),
    it(Containers, (1051.2, 506.0), NORTH),
    it(Containers, (1051.2, 521.0), SOUTH),
    it(Forklift, (1064.0, 472.0), EAST),
    it(ContainerLifter, (1064.0, 491.0), EAST),
    it(PortGoods, (1064.0, 508.0), EAST),
    it(YardCrane, (1097.0, 477.0), NORTH),
    it(Containers, (1088.0, 494.0), NORTH),
    it(Containers, (1103.2, 494.0), NORTH),
    it(Containers, (1088.0, 509.0), SOUTH),
    it(Containers, (1103.2, 509.0), NORTH),
    it(OpenContainer, (1087.0, 522.0), WEST),
    it(Logs, (1100.0, 523.0), NORTH),
];

/// The quay, on both sides of the crane, whose arm reaches over the ships.
const QUAY: [Standing; 14] = [
    it(QuayCrane, (950.0, 690.0), SOUTH),
    it(Containers, (910.0, 670.0), SOUTH),
    it(Containers, (925.2, 670.0), NORTH),
    it(Containers, (910.0, 685.0), NORTH),
    it(Containers, (925.2, 685.0), SOUTH),
    it(Containers, (977.0, 670.0), NORTH),
    it(Containers, (992.2, 670.0), SOUTH),
    it(Containers, (977.0, 685.0), SOUTH),
    it(Containers, (992.2, 685.0), NORTH),
    it(PortTruck, (984.0, 700.0), SOUTH),
    it(ContainerLifter, (1012.0, 678.0), SOUTH),
    it(Logs, (1030.0, 672.0), SOUTH),
    it(Logs, (1030.0, 682.0), SOUTH),
    it(PortGoods, (1018.0, 696.0), SOUTH),
];

const fn it(kind: BuildingKind, at: Point, towards: (f32, f32)) -> Standing {
    Standing { kind, at, towards }
}

/// The yard is north of the coast road, and its gate looks at that road.
const TO_THE_ROAD: Moved =
    Moved { from: (1070.0, 440.0), to: (1052.7, 651.9), along: ((1.0, 0.0), (-103.7, -3.7)) };
const TO_THE_SHORE: Moved =
    Moved { from: (900.0, 640.0), to: (906.0, 640.0), along: ((1.0, 0.0), (1.0, 0.0)) };

pub(super) fn standing() -> impl Iterator<Item = Standing> {
    let yard = YARD.into_iter().map(|it| TO_THE_ROAD.standing(it));
    yard.chain(QUAY.into_iter().map(|it| TO_THE_SHORE.standing(it)))
}

/// The yard behind the gate, and the quay. Nothing in there looks at a street.
#[cfg(test)]
pub(crate) fn inside() -> [Lot; 2] {
    let yard = Area { low: (1025.0, 462.0), high: (1112.0, 545.0) };
    let quay = Area { low: (900.0, 660.0), high: (1040.0, 720.0) };
    [(yard, TO_THE_ROAD), (quay, TO_THE_SHORE)].map(|(area, to)| {
        let (wide, deep) = area.size();
        Lot::around(to.point(area.middle()), (wide / 2.0, deep / 2.0), to.turn((1.0, 0.0)))
    })
}
