//! Quality tiers: what the player picks, and what the game then draws on each platform.

/// What the player picks: how much the game may spend on looks. What each tier draws depends on the
/// [`Platform`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PartialOrd, Ord)]
pub enum Quality {
    /// The tier that must hold 60 fps on the lowest device of the platform.
    Low,
    /// The ordinary device of the platform.
    #[default]
    Medium,
    /// A strong device of the platform.
    High,
}

/// Where the game runs, from the one that can draw the least.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum Platform {
    /// A browser, on a phone or on a computer.
    Browser,
    /// The Android or iPhone app.
    Phone,
    /// A computer whose graphics chip is built into its processor, as in most laptops.
    BuiltInChip,
    /// The game installed on a computer.
    Computer,
}

impl Platform {
    /// Every platform, from the one that can draw the least.
    pub const ALL: [Self; 4] = [Self::Browser, Self::Phone, Self::BuiltInChip, Self::Computer];

    /// Whether this is a computer, with any graphics chip.
    #[must_use]
    pub fn is_computer(self) -> bool {
        matches!(self, Self::BuiltInChip | Self::Computer)
    }

    /// The platform of this build. A computer finds out later which graphics chip it has.
    #[must_use]
    pub const fn of_this_build() -> Self {
        if cfg!(target_arch = "wasm32") {
            Self::Browser
        } else if cfg!(any(target_os = "android", target_os = "ios")) {
            Self::Phone
        } else {
            Self::Computer
        }
    }

    /// The name used on the command line and in the budgets.
    #[must_use]
    pub fn name(self) -> &'static str {
        match self {
            Self::Browser => "browser",
            Self::Phone => "phone",
            Self::BuiltInChip => "built-in-chip",
            Self::Computer => "computer",
        }
    }

    /// Reads a name that [`Platform::name`] gives.
    #[must_use]
    pub fn from_name(name: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|platform| platform.name() == name)
    }
}

/// What the game draws, from the least to the most. A tier is another level on each platform.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum Level {
    /// The lowest tier of a browser.
    Least,
    /// The lowest tier of a phone.
    Light,
    /// The first level with shadows, and the lowest tier of a computer.
    Medium,
    /// Sharp shadows, and whole models far away.
    Strong,
    /// Only for a computer with a graphics card.
    Full,
}

/// The renderer knobs one level turns on.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct RenderSettings {
    /// Samples of multi-sample anti-aliasing; 1 turns it off.
    pub msaa_samples: u32,
    /// Whether the sun casts shadows at all.
    pub shadows: bool,
    /// Width and height of each shadow map, a power of two.
    pub shadow_map_size: usize,
    /// How many shadow cascades cover the view.
    pub cascades: usize,
    /// How far from the player shadows reach under a strong sun, in metres.
    pub shadow_distance: u16,
    /// How many street lamps light at once at night.
    pub street_lamps: u8,
    /// How many bulbs of shops and stalls light at once at night.
    pub bulbs: u8,
    /// How many lamps of bikes and cars light the road at once.
    pub beams: u8,
    /// How many drops fall in each block of the air. The rules of the rain stay the same.
    pub rain: u16,
    /// How many splashes and puffs of dust live at once.
    pub puffs: u16,
    /// In how many steps the light goes through the clouds. More steps give them more volume.
    pub cloud_steps: u8,
    /// How far sharp shadows reach on a dry day without a strong sun, in metres. Without a number,
    /// only a strong sun and the evening cast them.
    pub everyday_shadow_distance: Option<u16>,
    /// Whether the folds of the picture get a soft shade, which only a graphics card can pay for.
    pub folds: bool,
}

/// The tier a start begins with: the saved one, or the first-start default.
///
/// The first start takes the lowest tier in a browser and on a phone: no phone has held 60 fps yet.
/// A computer takes the middle tier, unless its graphics chip is built into the processor.
#[must_use]
pub fn initial_tier(saved: Option<Quality>, platform: Platform) -> Quality {
    saved.unwrap_or(match platform {
        Platform::Browser | Platform::Phone | Platform::BuiltInChip => Quality::Low,
        Platform::Computer => Quality::Medium,
    })
}

impl Quality {
    /// Every tier, from the lowest to the highest.
    pub const ALL: [Self; 3] = [Self::Low, Self::Medium, Self::High];

    /// The name written to the settings file.
    #[must_use]
    pub fn name(self) -> &'static str {
        match self {
            Self::Low => "low",
            Self::Medium => "medium",
            Self::High => "high",
        }
    }

    /// Reads a stored name, ignoring case and surrounding spaces.
    ///
    /// Anything unknown means no choice was saved.
    #[must_use]
    pub fn from_name(name: &str) -> Option<Self> {
        match name.trim().to_ascii_lowercase().as_str() {
            "low" => Some(Self::Low),
            "medium" => Some(Self::Medium),
            "high" => Some(Self::High),
            _ => None,
        }
    }

    /// The next tier, wrapping from the highest back to the lowest.
    #[must_use]
    pub fn next(self) -> Self {
        match self {
            Self::Low => Self::Medium,
            Self::Medium => Self::High,
            Self::High => Self::Low,
        }
    }

    /// What this tier draws on `platform`.
    #[must_use]
    pub fn on(self, platform: Platform) -> Level {
        match (self, platform) {
            (Self::Low, Platform::Browser) => Level::Least,
            (Self::Low, Platform::Phone | Platform::BuiltInChip) => Level::Light,
            (Self::Low, Platform::Computer)
            | (Self::Medium, Platform::Browser | Platform::Phone | Platform::BuiltInChip) => {
                Level::Medium
            }
            (Self::Medium, Platform::Computer)
            | (Self::High, Platform::Browser | Platform::Phone) => Level::Strong,
            (Self::High, Platform::BuiltInChip | Platform::Computer) => Level::Full,
        }
    }
}

impl Level {
    /// Every level, from the least to the most.
    pub const ALL: [Self; 5] = [Self::Least, Self::Light, Self::Medium, Self::Strong, Self::Full];

    /// Whether this is a level for the weakest devices, which hides or simplifies what is far.
    #[must_use]
    pub fn is_light(self) -> bool {
        self <= Self::Light
    }

    /// What this level turns on in the renderer.
    ///
    /// No level asks for 8 MSAA samples: a browser commonly offers at most 4.
    #[must_use]
    pub fn settings(self) -> RenderSettings {
        match self {
            Self::Least => RenderSettings {
                msaa_samples: 1,
                shadows: false,
                shadow_map_size: 1024,
                cascades: 1,
                shadow_distance: 25,
                street_lamps: 1,
                bulbs: 1,
                beams: 1,
                rain: 60,
                puffs: 80,
                cloud_steps: 4,
                folds: false,
                everyday_shadow_distance: None,
            },
            Self::Light => RenderSettings {
                street_lamps: 2,
                bulbs: 2,
                beams: 2,
                rain: 100,
                puffs: 150,
                ..Self::Least.settings()
            },
            Self::Medium => RenderSettings {
                msaa_samples: 2,
                shadows: true,
                shadow_map_size: 2048,
                cascades: 2,
                shadow_distance: 25,
                street_lamps: 4,
                bulbs: 6,
                beams: 5,
                rain: 170,
                puffs: 250,
                cloud_steps: 8,
                folds: false,
                everyday_shadow_distance: None,
            },
            Self::Strong => RenderSettings {
                msaa_samples: 4,
                shadows: true,
                shadow_map_size: 4096,
                cascades: 4,
                shadow_distance: 50,
                street_lamps: 6,
                bulbs: 10,
                beams: 7,
                rain: 260,
                puffs: 400,
                cloud_steps: 14,
                folds: false,
                everyday_shadow_distance: None,
            },
            Self::Full => RenderSettings {
                // With 8, a frame takes 0.5 ms longer on an RTX 4070, and a still picture looks the same.
                msaa_samples: 4,
                shadow_distance: 150,
                street_lamps: 10,
                bulbs: 16,
                beams: 8,
                rain: 380,
                puffs: 600,
                cloud_steps: 24,
                folds: true,
                everyday_shadow_distance: Some(60),
                ..Self::Strong.settings()
            },
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_higher_tier_draws_more_on_every_platform() {
        for platform in Platform::ALL {
            let levels = Quality::ALL.map(|tier| tier.on(platform));
            assert!(levels.windows(2).all(|pair| pair[0] < pair[1]), "{platform:?}: {levels:?}");
        }
    }

    #[test]
    fn the_lowest_tier_draws_more_on_a_phone_and_most_on_a_computer() {
        let lowest = Platform::ALL.map(|platform| Quality::Low.on(platform));
        assert_eq!(lowest, [Level::Least, Level::Light, Level::Light, Level::Medium]);
    }

    #[test]
    fn each_level_costs_at_least_as_much_as_the_one_under_it() {
        for pair in Level::ALL.windows(2) {
            let (under, over) = (pair[0].settings(), pair[1].settings());
            assert!(over.msaa_samples >= under.msaa_samples);
            assert!(over.shadow_map_size >= under.shadow_map_size);
            assert!(over.cascades >= under.cascades);
            assert!(over.shadow_distance >= under.shadow_distance);
            assert!(over.street_lamps > under.street_lamps);
            assert!(over.bulbs > under.bulbs);
            assert!(over.beams > under.beams);
            assert!(over.rain > under.rain);
            assert!(over.puffs > under.puffs);
        }
    }

    #[test]
    fn only_the_light_levels_turn_the_expensive_parts_off() {
        for level in Level::ALL {
            let RenderSettings { msaa_samples, shadows, .. } = level.settings();
            assert_eq!((msaa_samples == 1, !shadows), (level.is_light(), level.is_light()));
        }
    }

    #[test]
    fn platform_names_round_trip() {
        for platform in Platform::ALL {
            assert_eq!(Platform::from_name(platform.name()), Some(platform));
        }
        assert_eq!(Platform::from_name("console"), None);
    }

    #[test]
    fn names_round_trip() {
        for quality in Quality::ALL {
            assert_eq!(Quality::from_name(quality.name()), Some(quality));
        }
    }

    #[test]
    fn a_stored_name_ignores_case_and_spaces() {
        assert_eq!(Quality::from_name("  HIGH\n"), Some(Quality::High));
    }

    #[test]
    fn an_unknown_name_means_no_choice() {
        assert_eq!(Quality::from_name("ultra"), None);
        assert_eq!(Quality::from_name(""), None);
    }

    #[test]
    fn next_wraps_around() {
        assert_eq!(Quality::Low.next(), Quality::Medium);
        assert_eq!(Quality::Medium.next(), Quality::High);
        assert_eq!(Quality::High.next(), Quality::Low);
    }

    #[test]
    fn the_default_is_the_middle_tier() {
        assert_eq!(Quality::default(), Quality::Medium);
    }

    #[test]
    fn the_first_start_in_a_browser_or_on_a_phone_is_the_lowest_tier() {
        assert_eq!(initial_tier(None, Platform::Browser), Quality::Low);
        assert_eq!(initial_tier(None, Platform::Phone), Quality::Low);
    }

    #[test]
    fn the_first_start_on_a_computer_is_the_middle_tier() {
        assert_eq!(initial_tier(None, Platform::Computer), Quality::Medium);
    }

    #[test]
    fn a_saved_tier_wins_on_every_platform() {
        for platform in Platform::ALL {
            assert_eq!(initial_tier(Some(Quality::High), platform), Quality::High);
            assert_eq!(initial_tier(Some(Quality::Low), platform), Quality::Low);
        }
    }
}
