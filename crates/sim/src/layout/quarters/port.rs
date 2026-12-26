//! The port, in the south-east: containers, trucks that wait for the customs, and a bit of beach.

use super::{Area, Quarter, Standing, Zone, lane};
use crate::{
    map::{
        BuildingKind::{
            self, BeachTerrace, ContainerLifter, Containers, CustomsHouse, Forklift, Logs,
            OpenContainer, PortGate, PortGoods, PortTruck, YardCrane,
        },
        Layout, Life, Place, PlaceKind,
    },
    soil::Soil,
};

/// Its ground.
const AREA: Area = Area { low: (790.0, 380.0), high: (1190.0, 760.0) };
/// The yard behind the gate, and the quay. Nothing in there looks at a street.
#[cfg(test)]
pub(crate) const INSIDE: [Area; 2] = [
    Area { low: (1025.0, 462.0), high: (1112.0, 545.0) },
    Area { low: (884.0, 660.0), high: (1110.0, 766.0) },
];

/// Which way something looks.
const NORTH: (f32, f32) = (0.0, -1.0);
const SOUTH: (f32, f32) = (0.0, 1.0);
const EAST: (f32, f32) = (1.0, 0.0);
const WEST: (f32, f32) = (-1.0, 0.0);

/// The trucks that wait at the gate, the customs, the yard behind them, and the quay. Between the
/// rows, a truck gets through, and so does a bike.
pub(super) const STANDING: [Standing; 60] = [
    // The trucks wait on the right of the road. They have come from the crossroads.
    it(PortTruck, (1106.0, 430.4), SOUTH),
    it(PortTruck, (1089.0, 430.4), SOUTH),
    it(PortTruck, (1072.0, 430.4), SOUTH),
    it(PortTruck, (1055.0, 430.4), SOUTH),
    it(PortTruck, (1038.0, 430.4), SOUTH),
    it(Containers, (1104.0, 421.0), SOUTH),
    it(Containers, (1088.8, 421.0), SOUTH),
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
    // Behind the quay. The way to the crane stays free.
    it(Containers, (892.8, 670.0), SOUTH),
    it(Containers, (908.0, 670.0), SOUTH),
    it(Containers, (923.2, 670.0), NORTH),
    it(Containers, (892.8, 685.0), NORTH),
    it(Containers, (908.0, 685.0), NORTH),
    it(Containers, (923.2, 685.0), SOUTH),
    it(Containers, (892.8, 700.0), SOUTH),
    it(Containers, (908.0, 700.0), SOUTH),
    it(ContainerLifter, (924.0, 699.0), WEST),
    it(Containers, (977.0, 670.0), NORTH),
    it(Containers, (992.2, 670.0), SOUTH),
    it(Containers, (1007.4, 670.0), SOUTH),
    it(Containers, (977.0, 685.0), SOUTH),
    it(Containers, (992.2, 685.0), NORTH),
    it(ContainerLifter, (1012.0, 686.0), SOUTH),
    it(Containers, (977.0, 700.0), NORTH),
    it(PortTruck, (994.0, 698.5), SOUTH),
    it(PortGoods, (1010.0, 701.0), SOUTH),
    it(Logs, (1030.0, 672.0), SOUTH),
    it(Logs, (1030.0, 682.0), SOUTH),
    it(Logs, (1030.0, 692.0), NORTH),
    // On the quay, on both sides of the crane.
    it(Containers, (911.0, 721.0), SOUTH),
    it(Logs, (909.0, 733.0), SOUTH),
    it(PortTruck, (927.0, 732.0), SOUTH),
    it(PortGoods, (930.0, 720.0), SOUTH),
    it(PortTruck, (971.0, 731.0), SOUTH),
    it(Forklift, (972.0, 720.5), EAST),
    it(PortGoods, (980.0, 720.0), SOUTH),
    it(Containers, (990.0, 731.0), NORTH),
    // The beach beside it.
    it(BeachTerrace, (1058.0, 713.5), SOUTH),
    it(BeachTerrace, (1090.0, 714.5), SOUTH),
];

const fn it(kind: BuildingKind, at: (f32, f32), towards: (f32, f32)) -> Standing {
    Standing { kind, at, towards }
}

pub(super) fn quarter() -> Quarter {
    let lanes = vec![
        // The road of the trucks, from the gate to the quay and back.
        lane(&[(1130.0, 440.0), (860.0, 440.0), (760.0, 440.0), (760.0, 310.0)], 0.6, Life::Port),
        lane(&[(1130.0, 440.0), (1130.0, 640.0), (860.0, 640.0)], 0.5, Life::Port),
        // Where the dockers eat and drink.
        lane(&[(860.0, 440.0), (860.0, 640.0)], 0.45, Life::Port),
        // Between the containers: short, dark, and only earth.
        lane(&[(860.0, 440.0), (1000.0, 530.0), (1130.0, 640.0)], 0.05, Life::Port),
    ];
    let places = vec![Place { kind: PlaceKind::Port, at: (1130.0, 440.0) }];
    Quarter { places, zone: Zone { area: AREA, layout: Layout::Grid, soil: Soil::Laterite }, lanes }
}
