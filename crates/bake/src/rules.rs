//! The largest size each model may use.

/// The largest size of a prop, in pixels.
pub const PROP: u32 = 512;
/// The largest size of the bike and of a sign, in pixels.
pub const BIKE_OR_SIGN: u32 = 1024;
/// The largest size any model may ask for, in pixels.
pub const LIMIT: u32 = 2048;

/// Returns the largest size of the model called `name`.
///
/// `asked` is the size the model set for itself, if it set one. Without it, a name that starts
/// with `bike` or `sign` gets [`BIKE_OR_SIGN`], and any other name gets [`PROP`].
#[must_use]
pub fn largest(name: &str, asked: Option<u32>) -> u32 {
    let default =
        if name.starts_with("bike") || name.starts_with("sign") { BIKE_OR_SIGN } else { PROP };
    asked.unwrap_or(default)
}

/// Reads the size a model set for itself from its recipe, a TOML file with an optional
/// `texture_px` key.
///
/// # Errors
///
/// Fails when the recipe is not TOML, or when `texture_px` is not a power of two from 64 to
/// [`LIMIT`].
pub fn asked(recipe: &str) -> Result<Option<u32>, RuleError> {
    let recipe: toml::Table =
        recipe.parse().map_err(|error: toml::de::Error| RuleError::NotToml(error.to_string()))?;
    let Some(size) = recipe.get("texture_px") else {
        return Ok(None);
    };
    let size = size
        .as_integer()
        .ok_or_else(|| RuleError::NotToml("texture_px is not a whole number".into()))?;
    match u32::try_from(size) {
        Ok(pixels) if pixels.is_power_of_two() && (crate::SMALLEST..=LIMIT).contains(&pixels) => {
            Ok(Some(pixels))
        }
        _ => Err(RuleError::BadSize(size)),
    }
}

/// Why a recipe gives no size.
#[derive(Clone, Debug, PartialEq, Eq, thiserror::Error)]
pub enum RuleError {
    /// The recipe is not valid TOML.
    #[error("the recipe is not valid TOML: {0}")]
    NotToml(String),
    /// The size is not one the game can stream.
    #[error("texture_px is {0}: it must be a power of two from 64 to 2048")]
    BadSize(i64),
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn prop_gets_512_px() {
        assert_eq!(largest("prop-bench", None), 512);
    }

    #[test]
    fn bike_gets_1024_px() {
        assert_eq!(largest("bike-side", None), 1024);
    }

    #[test]
    fn sign_gets_1024_px() {
        assert_eq!(largest("sign-pharmacy", None), 1024);
    }

    #[test]
    fn unknown_kind_gets_the_size_of_a_prop() {
        assert_eq!(largest("zone-street-day", None), 512);
    }

    #[test]
    fn model_that_sets_its_size_gets_it() {
        assert_eq!(largest("prop-bench", Some(2048)), 2048);
    }

    #[test]
    fn recipe_without_a_size_asks_for_none() {
        assert_eq!(asked("length_m = 1.5\ntriangles = 200\n"), Ok(None));
    }

    #[test]
    fn recipe_with_a_size_asks_for_it() {
        assert_eq!(asked("length_m = 1.5\ntexture_px = 2048\n"), Ok(Some(2048)));
    }

    #[test]
    fn size_that_is_not_a_power_of_two_is_refused() {
        assert_eq!(asked("texture_px = 1000\n"), Err(RuleError::BadSize(1000)));
    }

    #[test]
    fn size_over_the_limit_is_refused() {
        assert_eq!(asked("texture_px = 4096\n"), Err(RuleError::BadSize(4096)));
    }

    #[test]
    fn size_under_the_smallest_is_refused() {
        assert_eq!(asked("texture_px = 32\n"), Err(RuleError::BadSize(32)));
    }

    #[test]
    fn recipe_that_is_not_toml_is_refused() {
        assert!(matches!(asked("texture_px = = 3"), Err(RuleError::NotToml(_))));
    }
}
