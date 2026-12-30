//! How much of the town this device can hold.

use std::sync::OnceLock;

use benskin_sim::quality::Platform;

/// A phone that reports this much RAM has 6 GB on its box, in mebibytes. See `docs/reference/budgets.md`.
const ENOUGH_RAM: u64 = 4_800;

/// Whether every model of a map may stay loaded, so that none has to come during the ride.
pub(super) fn holds_the_whole_map(platform: Platform) -> bool {
    match platform {
        Platform::BuiltInChip | Platform::Computer => true,
        Platform::Phone => ram().is_some_and(|ram| ram >= ENOUGH_RAM),
        Platform::Browser => false,
    }
}

/// The RAM of this device in mebibytes, where the system writes it in a file.
fn ram() -> Option<u64> {
    static RAM: OnceLock<Option<u64>> = OnceLock::new();
    *RAM.get_or_init(|| ram_in(&std::fs::read_to_string("/proc/meminfo").ok()?))
}

fn ram_in(meminfo: &str) -> Option<u64> {
    let line = meminfo.lines().find_map(|line| line.strip_prefix("MemTotal:"))?;
    let kibibytes: u64 = line.trim().strip_suffix("kB")?.trim().parse().ok()?;
    Some(kibibytes / 1_024)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_ram_is_read_in_mebibytes() {
        let meminfo = "MemTotal:       11829248 kB\nMemFree:          204800 kB\n";
        assert_eq!(ram_in(meminfo), Some(11_552));
        assert_eq!(ram_in("nothing"), None);
    }
}
