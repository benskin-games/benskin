//! What the operating system says about this computer and this program.

use bevy::render::renderer::RenderAdapterInfo;

use crate::report::{ChipKind, Graphics};

/// The commit that was built, when the build says it.
pub(crate) const COMMIT: Option<&str> = option_env!("BENSKIN_COMMIT");

/// The most memory this program held so far, in megabytes.
///
/// Only Linux and Android say it without a new dependency.
pub(crate) fn peak_memory_mb() -> Option<f64> {
    if !cfg!(any(target_os = "linux", target_os = "android")) {
        return None;
    }
    peak_memory_in(&std::fs::read_to_string("/proc/self/status").ok()?)
}

fn peak_memory_in(status: &str) -> Option<f64> {
    let line = status.lines().find_map(|line| line.strip_prefix("VmHWM:"))?;
    let kibibytes: f64 = line.trim().strip_suffix("kB")?.trim().parse().ok()?;
    Some(kibibytes * 1_024.0 / 1_000_000.0)
}

/// The name of the processor, where the system writes it in a file.
pub(crate) fn processor() -> Option<String> {
    if !cfg!(any(target_os = "linux", target_os = "android")) {
        return None;
    }
    processor_in(&std::fs::read_to_string("/proc/cpuinfo").ok()?)
}

fn processor_in(cpuinfo: &str) -> Option<String> {
    let line = cpuinfo.lines().find(|line| line.starts_with("model name"))?;
    Some(line.split_once(':')?.1.trim().to_owned())
}

pub(crate) fn graphics(info: &RenderAdapterInfo) -> Graphics {
    Graphics {
        chip: info.name.clone(),
        // Bevy does not export the type of this field, and `wgpu` would be a new dependency.
        kind: chip_kind(&format!("{:?}", info.device_type), &info.name),
        api: format!("{:?}", info.backend),
        driver: format!("{} {}", info.driver, info.driver_info).trim().to_owned(),
    }
}

/// `claim` is the type the driver gives. A name known for software wins over it.
fn chip_kind(claim: &str, name: &str) -> ChipKind {
    const SOFTWARE: [&str; 5] = ["llvmpipe", "lavapipe", "softpipe", "swiftshader", "basic render"];
    let name = name.to_lowercase();
    if claim == "Cpu" || SOFTWARE.iter().any(|software| name.contains(software)) {
        return ChipKind::Software;
    }
    match claim {
        "DiscreteGpu" | "IntegratedGpu" => ChipKind::Real,
        _ => ChipKind::Unknown,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn peak_memory_is_the_high_water_mark_in_megabytes() {
        let status = "Name:\tbench\nVmPeak:\t 9000000 kB\nVmHWM:\t  250000 kB\nVmRSS:\t 100 kB\n";
        assert_eq!(peak_memory_in(status), Some(256.0));
    }

    #[test]
    fn a_system_without_a_high_water_mark_measures_no_memory() {
        assert_eq!(peak_memory_in("Name:\tbench\nVmRSS:\t 100 kB\n"), None);
    }

    #[test]
    fn the_processor_is_the_first_model_name() {
        let cpuinfo = "processor\t: 0\nmodel name\t: Fast One\n\nmodel name\t: Fast Two\n";
        assert_eq!(processor_in(cpuinfo).as_deref(), Some("Fast One"));
    }

    #[test]
    fn known_software_renderers_are_software_whatever_the_driver_claims() {
        for name in ["llvmpipe (LLVM 20)", "SwiftShader Device", "Microsoft Basic Render Driver"] {
            assert_eq!(chip_kind("DiscreteGpu", name), ChipKind::Software, "{name}");
        }
    }

    #[test]
    fn a_processor_that_draws_is_software() {
        assert_eq!(chip_kind("Cpu", "Some renderer"), ChipKind::Software);
    }

    #[test]
    fn a_chip_the_driver_calls_real_is_real() {
        assert_eq!(chip_kind("IntegratedGpu", "Adreno 610"), ChipKind::Real);
    }

    #[test]
    fn a_chip_nobody_vouches_for_is_unknown() {
        assert_eq!(chip_kind("Other", "WebKit WebGL"), ChipKind::Unknown);
        assert_eq!(chip_kind("VirtualGpu", "Virtio"), ChipKind::Unknown);
    }
}
