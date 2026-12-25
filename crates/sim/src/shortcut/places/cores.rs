//! Looks for shortcuts on several streets at the same time.

use crate::map::{Map, Street};

/// What `look` finds on each street, in the order of the streets. A large town takes a third of a second
/// on one core, so all of them look.
pub(super) fn of_each_street<T: Send>(
    map: &Map,
    look: impl Fn(usize, &Street) -> Vec<T> + Sync,
) -> Vec<T> {
    // A browser has one thread.
    let cores = if cfg!(target_arch = "wasm32") {
        1
    } else {
        std::thread::available_parallelism().map_or(1, usize::from)
    };
    // Each core takes every so many streets, for the long ones come one after the other.
    let of_core = |core: usize| {
        let streets = map.streets.iter().enumerate().skip(core).step_by(cores);
        streets.map(|(number, street)| (number, look(number, street))).collect::<Vec<_>>()
    };
    let mut found = if cores == 1 {
        of_core(0)
    } else {
        std::thread::scope(|scope| {
            let of_core = &of_core;
            let others: Vec<_> =
                (0..cores).map(|core| scope.spawn(move || of_core(core))).collect();
            let joined = others.into_iter().map(|it| it.join());
            joined
                .flat_map(|it| it.unwrap_or_else(|panic| std::panic::resume_unwind(panic)))
                .collect()
        })
    };
    found.sort_by_key(|(number, _)| *number);
    found.into_iter().flat_map(|(_, found)| found).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_streets_keep_their_order() {
        let map = Map::first(21);
        let numbers = of_each_street(&map, |number, _| vec![number; 2]);
        let wanted: Vec<_> = (0..map.streets.len()).flat_map(|number| [number; 2]).collect();
        assert_eq!(numbers, wanted);
    }
}
