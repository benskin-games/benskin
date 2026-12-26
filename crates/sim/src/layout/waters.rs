//! The three rivers of the large town and its coast. They come from beyond the map, and all of them end
//! in the sea. The large one is the great river of [the country](crate::country::great_river). Each one has few points, so that every bend is
//! as wide as those of a real river.

use super::Point;
use crate::{
    map::{Area, Street},
    water::{Quay, River, Waters},
};

/// The large river, from the first road to the sea in the east of the town: too deep for anyone.
const LARGE: [Point; 19] = [
    (1290.0, -960.0),
    (1240.0, -1090.0),
    (1170.0, -1240.0),
    (1020.0, -1335.0),
    (850.0, -1330.0),
    (690.0, -1200.0),
    (676.0, -1000.0),
    (650.0, -830.0),
    (572.0, -670.0),
    (552.0, -500.0),
    (550.0, -330.0),
    (556.0, -160.0),
    (606.0, -10.0),
    (672.0, 110.0),
    (708.0, 250.0),
    (706.0, 390.0),
    (728.0, 520.0),
    (752.0, 630.0),
    (770.0, 790.0),
];
/// The brook that leaves it in the east, takes a shorter way and joins it again. One can walk through it.
const BROOK: [Point; 12] = [
    (1419.0, -893.0),
    (1360.0, -850.0),
    (1230.0, -790.0),
    (1110.0, -700.0),
    (1002.0, -610.0),
    (982.0, -500.0),
    (945.0, -390.0),
    (872.0, -300.0),
    (788.0, -215.0),
    (712.0, -118.0),
    (662.0, -30.0),
    (634.0, 48.0),
];
/// The third one, between the centre and the old quarter: as narrow as the brook, but deep.
const NARROW: [Point; 18] = [
    (-420.0, -1420.0),
    (-330.0, -1230.0),
    (-268.0, -1090.0),
    (-226.0, -955.0),
    (-152.0, -835.0),
    (-98.0, -710.0),
    (-82.0, -570.0),
    (-98.0, -420.0),
    (-80.0, -290.0),
    (-92.0, -170.0),
    (-66.0, -60.0),
    (-74.0, 50.0),
    (-108.0, 170.0),
    (-150.0, 290.0),
    (-182.0, 400.0),
    (-178.0, 500.0),
    (-200.0, 610.0),
    (-190.0, 790.0),
];
/// The coast, from the west to the east. It goes on past both sides of the map.
const SHORE: [Point; 23] = [
    (-1500.0, 770.0),
    (-1000.0, 748.0),
    (-820.0, 728.0),
    (-650.0, 722.0),
    (-500.0, 734.0),
    (-380.0, 722.0),
    (-290.0, 698.0),
    (-190.0, 682.0),
    (-90.0, 680.0),
    (20.0, 692.0),
    (130.0, 712.0),
    (260.0, 722.0),
    (400.0, 742.0),
    (520.0, 752.0),
    (630.0, 745.0),
    (700.0, 722.0),
    (770.0, 712.0),
    (840.0, 722.0),
    (920.0, 738.0),
    (1040.0, 732.0),
    (1190.0, 738.0),
    (1400.0, 765.0),
    (2000.0, 800.0),
];
/// The beach: sand up to here.
pub(crate) const BEACH: Area = Area { low: (-770.0, 675.0), high: (1190.0, 800.0) };

/// The quay of the port. Its back lies where the beach starts.
const QUAYS: [Quay; 1] = [Quay { area: Area { low: (906.0, 722.0), high: (1006.0, 749.4) } }];

/// The brook. The map of the first road shows where it starts.
pub(super) fn brook() -> River {
    River::with_mouth(&BROOK, (1.0, 0.35, 3.7), (2.0, 60.0))
}

/// The rivers, the sea, the quay, and a bridge for each of these streets that crosses a river.
pub(crate) fn waters(streets: &[Street]) -> Waters {
    let rivers = vec![
        River::with_mouth(&LARGE, (5.0, 3.2, 3.2), (23.0, 330.0)),
        brook(),
        River::with_mouth(&NARROW, (1.0, 2.2, 1.6), (7.0, 170.0)),
    ];
    Waters::new(rivers, &SHORE).with_bridges(streets, &[]).with_quays(&QUAYS)
}
