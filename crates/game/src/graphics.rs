//! Which graphics interface the game asks for: Vulkan, or OpenGL where Vulkan would crash.

use bevy::render::settings::{Backends, WgpuLimits, WgpuSettings};

/// The oldest `PowerVR` driver whose Vulkan the game trusts.
///
/// Driver 24.3, on a Pixel 10 that never took an update, stops the game inside `vkQueueSubmit`
/// at the first frame. A newer driver counts as good until a phone shows otherwise.
const OLDEST_GOOD_POWERVR_DRIVER: u32 = 25;

/// True when the Vulkan driver of this phone is known to crash the game.
///
/// `gpu` and `driver` are the texts the driver gives about itself, such as
/// `PowerVR D-Series DXT-48-1536 MC1` and `24.3@6660496`. An old `PowerVR` driver may give no
/// version, so a text without one counts as old.
#[must_use]
pub fn vulkan_crashes(gpu: &str, driver: &str) -> bool {
    let major = driver.split('.').next().and_then(|major| major.trim().parse::<u32>().ok());
    gpu.contains("PowerVR") && major.is_none_or(|major| major < OLDEST_GOOD_POWERVR_DRIVER)
}

/// Draws with OpenGL, inside the limits of a browser.
///
/// Bevy builds compute shaders at the start that OpenGL ES refuses, and then stops the game. No
/// compute, as in the browser version, means that Bevy never builds them. The size of a texture
/// keeps its usual limit, because a phone's screen is longer than the 2,048 pixels of a browser.
pub fn use_opengl(settings: &mut WgpuSettings) {
    settings.backends = Some(Backends::GL);
    settings.constrained_limits =
        Some(WgpuLimits::downlevel_webgl2_defaults().using_resolution(WgpuLimits::default()));
}

/// True when this phone must draw with OpenGL: its Vulkan is missing or crashes the game.
#[cfg(target_os = "android")]
#[must_use]
pub fn needs_opengl() -> bool {
    let mut descriptor = wgpu::InstanceDescriptor::new_without_display_handle();
    descriptor.backends = Backends::VULKAN;
    let instance = wgpu::Instance::new(descriptor);
    let adapters = bevy::tasks::block_on(instance.enumerate_adapters(Backends::VULKAN));
    adapters.first().is_none_or(|adapter| {
        let info = adapter.get_info();
        vulkan_crashes(&info.name, &info.driver_info)
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_first_pixel_10_driver_crashes() {
        assert!(vulkan_crashes("PowerVR D-Series DXT-48-1536 MC1", "24.3@6660496"));
    }

    #[test]
    fn an_updated_pixel_10_keeps_vulkan() {
        assert!(!vulkan_crashes("PowerVR D-Series DXT-48-1536 MC1", "25.1@6794074"));
    }

    #[test]
    fn a_powervr_driver_without_a_version_crashes() {
        assert!(vulkan_crashes("PowerVR Rogue GE8320", "?"));
    }

    #[test]
    fn other_phones_keep_vulkan() {
        assert!(!vulkan_crashes("Mali-G57 MC2", "v1.r32p1-01eac0"));
        assert!(!vulkan_crashes("Adreno (TM) 610", "Driver Build: 1.0"));
    }

    #[test]
    fn opengl_runs_without_compute() {
        let mut settings = WgpuSettings::default();
        use_opengl(&mut settings);
        let limits = settings.constrained_limits.expect("OpenGL sets limits");
        assert_eq!(settings.backends, Some(Backends::GL));
        assert_eq!(limits.max_compute_workgroup_size_x, 0);
        assert_eq!(limits.max_storage_textures_per_shader_stage, 0);
    }

    #[test]
    fn opengl_draws_on_a_screen_longer_than_a_browser_allows() {
        let mut settings = WgpuSettings::default();
        use_opengl(&mut settings);
        let limits = settings.constrained_limits.expect("OpenGL sets limits");
        assert!(limits.max_texture_dimension_2d >= 4096);
    }
}
