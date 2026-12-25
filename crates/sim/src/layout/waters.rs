//! The three rivers of the large town and its coast. Nobody knows where the rivers start: they come
//! from beyond the north, and all of them end in the sea.

use super::Point;
use crate::{
    map::{Area, Street},
    water::{Quay, River, Waters},
};

/// The large river, in the west: too deep for anyone.
const LARGE: [Point; 14] = [
    (-538.0, -1400.0),
    (-533.0, -1060.0),
    (-527.0, -900.0),
    (-534.0, -750.0),
    (-526.0, -600.0),
    (-533.0, -430.0),
    (-527.0, -205.0),
    (-533.0, -30.0),
    (-528.0, 110.0),
    (-515.0, 215.0),
    (-440.0, 330.0),
    (-402.0, 425.0),
    (-415.0, 560.0),
    (-400.0, 745.0),
];
/// The brook that joins it between the hill and the old quarter. One can walk through it.
const BROOK: [Point; 15] = [
    (-262.0, -1400.0),
    (-237.0, -1060.0),
    (-228.0, -960.0),
    (-235.0, -860.0),
    (-170.0, -800.0),
    (-95.0, -770.0),
    (-84.0, -650.0),
    (-96.0, -500.0),
    (-86.0, -380.0),
    (-96.0, -270.0),
    (-150.0, -209.0),
    (-260.0, -207.0),
    (-380.0, -211.0),
    (-480.0, -207.0),
    (-527.0, -205.0),
];
/// The third one, in the east: as narrow as the brook, but deep.
const NARROW: [Point; 15] = [
    (690.0, -1400.0),
    (672.0, -1040.0),
    (660.0, -900.0),
    (640.0, -760.0),
    (575.0, -690.0),
    (556.0, -620.0),
    (558.0, -480.0),
    (554.0, -340.0),
    (560.0, -150.0),
    (600.0, -30.0),
    (690.0, 90.0),
    (702.0, 200.0),
    (698.0, 420.0),
    (703.0, 600.0),
    (700.0, 760.0),
];
/// The coast, from the west to the east. It goes on past both sides of the map.
const SHORE: [Point; 16] = [
    (-1500.0, 760.0),
    (-820.0, 728.0),
    (-620.0, 718.0),
    (-450.0, 733.0),
    (-300.0, 722.0),
    (-150.0, 700.0),
    (0.0, 690.0),
    (150.0, 702.0),
    (300.0, 728.0),
    (420.0, 746.0),
    (520.0, 752.0),
    (640.0, 744.0),
    (780.0, 738.0),
    (960.0, 726.0),
    (1190.0, 736.0),
    (2000.0, 770.0),
];
/// Where the road from the market to the lowland crosses the large river: a bridge of stone from
/// before all the others.
const PAVED: [Point; 1] = [(-402.0, 425.0)];

/// The quay of the port. Its back lies where the beach starts.
const QUAYS: [Quay; 1] = [Quay { area: Area { low: (900.0, 714.6), high: (1000.0, 742.0) } }];

/// The ground that the rivers and the beach need beside the quarters and the roads. No two areas of
/// the map overlap.
pub(super) const OPEN: [Area; 17] = [
    // Along the large river, between the track in the bush and the quarters.
    Area { low: (-550.0, -960.0), high: (-510.0, -780.0) },
    Area { low: (-550.0, -720.0), high: (-510.0, -680.0) },
    Area { low: (-550.0, -620.0), high: (-510.0, -60.0) },
    Area { low: (-550.0, 0.0), high: (-510.0, 200.0) },
    Area { low: (-550.0, 200.0), high: (-450.0, 300.0) },
    // The brook, between the bus station and the boulevard.
    Area { low: (-190.0, -860.0), high: (-30.0, -780.0) },
    // The same brook, between the hill and the boulevard.
    Area { low: (-110.0, -620.0), high: (-70.0, -200.0) },
    // The narrow river, down to the road in the east.
    Area { low: (610.0, -980.0), high: (730.0, -860.0) },
    Area { low: (610.0, -800.0), high: (730.0, -680.0) },
    Area { low: (510.0, -120.0), high: (730.0, 60.0) },
    // The coast.
    Area { low: (-770.0, 700.0), high: (-450.0, 760.0) },
    Area { low: (-450.0, 460.0), high: (-190.0, 760.0) },
    Area { low: (-190.0, 620.0), high: (190.0, 760.0) },
    Area { low: (190.0, 460.0), high: (350.0, 760.0) },
    // Between the village of the fishers and the port.
    Area { low: (730.0, 500.0), high: (790.0, 760.0) },
    // The narrow river again, beside the ministries.
    Area { low: (550.0, -340.0), high: (730.0, -180.0) },
    Area { low: (510.0, -200.0), high: (550.0, -180.0) },
];
/// The beach: sand up to here.
pub(crate) const BEACH: Area = Area { low: (-770.0, 690.0), high: (1190.0, 800.0) };

/// The rivers, the sea, the quay, and a bridge for each of these streets that crosses a river.
pub(crate) fn waters(streets: &[Street]) -> Waters {
    let rivers = vec![
        River::through(&LARGE, 5.0, 3.2, 3.2),
        River::through(&BROOK, 1.0, 0.35, 3.7),
        River::through(&NARROW, 1.0, 2.2, 1.6),
    ];
    Waters::new(rivers, &SHORE).with_bridges(streets, &PAVED).with_quays(&QUAYS)
}
