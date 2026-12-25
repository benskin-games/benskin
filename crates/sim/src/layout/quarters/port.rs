//! The port, in the south-east: containers, trucks that wait for the customs, and a bit of beach.

use super::{Area, Quarter, Zone, lane};
use crate::{
    map::{Layout, Life, Place, PlaceKind},
    soil::Soil,
};

/// Its ground.
const AREA: Area = Area { low: (790.0, 380.0), high: (1190.0, 760.0) };

pub(super) fn quarter() -> Quarter {
    let lanes = vec![
        // The road of the trucks, from the gate to the quay and back.
        lane(
            &[(1130.0, 440.0), (860.0, 440.0), (760.0, 440.0), (760.0, 310.0)],
            0.6,
            Life::Station,
        ),
        lane(&[(1130.0, 440.0), (1130.0, 640.0), (860.0, 640.0)], 0.5, Life::Quiet),
        lane(&[(860.0, 640.0), (860.0, 440.0)], 0.3, Life::Trade),
        // Between the containers: short, dark, and only earth.
        lane(&[(860.0, 440.0), (1000.0, 530.0), (1130.0, 640.0)], 0.05, Life::Quiet),
    ];
    let places = vec![Place { kind: PlaceKind::Port, at: (1130.0, 440.0) }];
    Quarter { places, zone: Zone { area: AREA, layout: Layout::Grid, soil: Soil::Laterite }, lanes }
}
