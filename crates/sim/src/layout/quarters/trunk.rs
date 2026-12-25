//! The large roads that the newest quarters start from, and the ground beside them.

use super::{Area, Street, lane};
use crate::map::Life;

/// The ground of these roads. No two areas of the map overlap.
pub(in crate::layout) const OPEN: [Area; 12] = [
    // The boulevard, in the west and in the east of the main street.
    Area { low: (-550.0, -680.0), high: (-30.0, -620.0) },
    Area { low: (30.0, -680.0), high: (550.0, -620.0) },
    // The road in the east, from the heavy axis to the stadium, and its street to the new quarter.
    Area { low: (730.0, -120.0), high: (790.0, 340.0) },
    Area { low: (510.0, 60.0), high: (730.0, 200.0) },
    // The same road, on to the port.
    Area { low: (730.0, 340.0), high: (790.0, 500.0) },
    // The old bypass, on both sides of the road out, and the track to the university.
    Area { low: (-190.0, -780.0), high: (-30.0, -680.0) },
    Area { low: (30.0, -780.0), high: (190.0, -680.0) },
    Area { low: (-550.0, -780.0), high: (-510.0, -720.0) },
    // The road to the other towns. It ends at the toll.
    Area { low: (790.0, -1040.0), high: (1190.0, -980.0) },
    // The old road to the toll: earth, bends, and nobody who looks at papers.
    Area { low: (610.0, -860.0), high: (730.0, -800.0) },
    Area { low: (790.0, -860.0), high: (1190.0, -780.0) },
    Area { low: (1130.0, -980.0), high: (1190.0, -860.0) },
];

/// Where the road to the other towns leaves the map.
pub(in crate::layout) const TOLL: (f32, f32) = (1160.0, -1010.0);

/// The large power lines. Each starts at the power station or at another line, and all their points
/// lie on streets.
pub(in crate::layout) const POWER: [&[(f32, f32)]; 5] = [
    // From the factories to the bus station.
    &[(400.0, -830.0), (400.0, -1010.0), (0.0, -1010.0)],
    // The boulevard, to both sides.
    &[(400.0, -830.0), (400.0, -650.0), (0.0, -650.0), (-601.0, -650.0)],
    &[(400.0, -650.0), (540.0, -650.0), (600.0, -630.0), (760.0, -630.0)],
    // The main street, down to the market.
    &[(0.0, -650.0), (0.0, -150.0), (0.0, 430.0)],
    // The heavy axis, then the road in the east to the stadium.
    &[(0.0, -150.0), (760.0, -150.0), (760.0, 310.0), (400.0, 310.0)],
];

pub(in crate::layout) fn lanes() -> Vec<Vec<Street>> {
    vec![
        lane(&[(-601.0, -650.0), (0.0, -650.0)], 0.8, Life::Avenue),
        lane(&[(0.0, -650.0), (540.0, -650.0)], 0.95, Life::Avenue),
        // Behind the houses of the boulevard: short, and in a bad state.
        lane(&[(-350.0, -760.0), (-150.0, -740.0), (0.0, -760.0)], 0.15, Life::Quiet),
        lane(&[(0.0, -760.0), (120.0, -740.0), (120.0, -650.0)], 0.2, Life::Quiet),
        lane(&[(-150.0, -740.0), (-150.0, -650.0)], 0.15, Life::Quiet),
        lane(&[(540.0, -650.0), (600.0, -630.0)], 0.5, Life::Estate),
        lane(&[(760.0, -150.0), (760.0, 310.0), (640.0, 310.0)], 0.9, Life::OpenRoad),
        // The good road around the quarters in the east, down to the port.
        lane(&[(760.0, -150.0), (1130.0, -150.0), (1130.0, 440.0)], 0.9, Life::OpenRoad),
        lane(&[(480.0, 90.0), (760.0, 90.0)], 0.4, Life::OpenRoad),
        lane(&[(760.0, -1010.0), TOLL], 0.95, Life::OpenRoad),
        lane(
            &[
                (520.0, -830.0),
                (760.0, -830.0),
                (880.0, -810.0),
                (1000.0, -832.0),
                (1160.0, -820.0),
                TOLL,
            ],
            0.1,
            Life::OpenRoad,
        ),
    ]
}
