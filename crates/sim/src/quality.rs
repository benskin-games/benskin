//! Quality tiers: what the game turns on for a weak phone, a computer or a strong one.

/// How much the game may spend on looks, from the weakest phone up.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PartialOrd, Ord)]
pub enum Quality {
    /// The weakest phone: the tier that must hold 60 fps.
    Low,
    /// The ordinary phone, computer or browser.
    #[default]
    Medium,
    /// A strong computer.
    High,
}

/// The renderer knobs one tier turns on.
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
    /// How many street lamps light at once at night.
    pub street_lamps: u8,
    /// How many bulbs of shops and stalls light at once at night.
    pub bulbs: u8,
    /// How many drops fall in each block of the air. The rules of the rain stay the same.
    pub rain: u16,
    /// How many splashes and puffs of dust live at once.
    pub puffs: u16,
}

/// The tier a start begins with: the saved one, or the first-start default.
///
/// The first start on the web takes the lowest tier, because a phone is the
/// weakest machine the game runs on. Elsewhere the first start takes the middle tier.
#[must_use]
pub fn initial_tier(saved: Option<Quality>, is_web: bool) -> Quality {
    saved.unwrap_or(if is_web { Quality::Low } else { Quality::Medium })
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

    /// What this tier turns on in the renderer.
    ///
    /// No tier asks for 8 MSAA samples: a browser commonly offers at most 4.
    #[must_use]
    pub fn settings(self) -> RenderSettings {
        match self {
            Self::Low => RenderSettings {
                msaa_samples: 1,
                shadows: false,
                shadow_map_size: 1024,
                cascades: 1,
                street_lamps: 2,
                bulbs: 2,
                rain: 50,
                puffs: 96,
            },
            Self::Medium => RenderSettings {
                msaa_samples: 2,
                shadows: true,
                shadow_map_size: 2048,
                cascades: 2,
                street_lamps: 4,
                bulbs: 6,
                rain: 80,
                puffs: 160,
            },
            Self::High => RenderSettings {
                msaa_samples: 4,
                shadows: true,
                shadow_map_size: 4096,
                cascades: 4,
                street_lamps: 6,
                bulbs: 10,
                rain: 120,
                puffs: 256,
            },
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_tiers_are_ordered_from_the_weakest_phone_up() {
        assert!(Quality::Low < Quality::Medium && Quality::Medium < Quality::High);
    }

    #[test]
    fn each_tier_costs_at_least_as_much_as_the_one_under_it() {
        for pair in Quality::ALL.windows(2) {
            let (under, over) = (pair[0].settings(), pair[1].settings());
            assert!(over.msaa_samples >= under.msaa_samples);
            assert!(over.shadow_map_size >= under.shadow_map_size);
            assert!(over.cascades >= under.cascades);
            assert!(over.street_lamps >= under.street_lamps);
            assert!(over.bulbs >= under.bulbs);
            assert!(over.rain >= under.rain);
            assert!(over.puffs >= under.puffs);
        }
    }

    #[test]
    fn the_lowest_tier_turns_the_expensive_parts_off() {
        let low = Quality::Low.settings();
        assert_eq!(low.msaa_samples, 1);
        assert!(!low.shadows);
    }

    #[test]
    fn a_higher_tier_turns_shadows_on() {
        assert!(Quality::Medium.settings().shadows);
        assert!(Quality::High.settings().shadows);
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
    fn the_first_start_on_the_web_is_the_lowest_tier() {
        assert_eq!(initial_tier(None, true), Quality::Low);
    }

    #[test]
    fn the_first_start_elsewhere_is_the_middle_tier() {
        assert_eq!(initial_tier(None, false), Quality::Medium);
    }

    #[test]
    fn a_saved_tier_wins_on_every_platform() {
        for is_web in [false, true] {
            assert_eq!(initial_tier(Some(Quality::High), is_web), Quality::High);
            assert_eq!(initial_tier(Some(Quality::Low), is_web), Quality::Low);
        }
    }
}
