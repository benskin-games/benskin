//! What the operating system says about this computer and this program.

use bevy::render::renderer::RenderAdapterInfo;

use crate::report::{ChipKind, Graphics};

/// The commit that was built, when the build says it.
pub(crate) const COMMIT: Option<&str> = option_env!("BENSKIN_COMMIT");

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

/// The RAM of this device in mebibytes, where the system writes it in a file. A phone reports a
/// little less than its box says.
pub(crate) fn ram_mib() -> Option<u64> {
    if !cfg!(any(target_os = "linux", target_os = "android")) {
        return None;
    }
    ram_in(&std::fs::read_to_string("/proc/meminfo").ok()?)
}

fn ram_in(meminfo: &str) -> Option<u64> {
    let line = meminfo.lines().find_map(|line| line.strip_prefix("MemTotal:"))?;
    let kibibytes: u64 = line.trim().strip_suffix("kB")?.trim().parse().ok()?;
    Some(kibibytes / 1_024)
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
    fn the_processor_is_the_first_model_name() {
        let cpuinfo = "processor\t: 0\nmodel name\t: Fast One\n\nmodel name\t: Fast Two\n";
        assert_eq!(processor_in(cpuinfo).as_deref(), Some("Fast One"));
    }

    #[test]
    fn the_ram_is_in_mebibytes() {
        let meminfo = "MemTotal:       11829248 kB\nMemFree:          204800 kB\n";
        assert_eq!(ram_in(meminfo), Some(11_552));
        assert_eq!(ram_in("MemFree: 204800 kB\n"), None);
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
