//! The limits, read from the page people read: `docs/reference/budgets.md`.

/// The one place that holds the budgets.
const PAGE: &str = include_str!("../../../docs/reference/budgets.md");

/// Why the budgets page was refused.
#[derive(Debug, thiserror::Error, PartialEq, Eq)]
#[error(
    "docs/reference/budgets.md: the {platform} limit of \"{row}\" must start with a number{unit}"
)]
pub struct BudgetError {
    platform: String,
    row: &'static str,
    unit: &'static str,
}

/// The column of the budgets for the system this build is for.
#[must_use]
pub const fn this_platform() -> &'static str {
    if cfg!(target_arch = "wasm32") {
        "browser"
    } else if cfg!(any(target_os = "android", target_os = "ios")) {
        "phone"
    } else {
        "computer"
    }
}

/// What one frame may cost.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Budgets {
    /// The longest that 99% of frames may take, in milliseconds.
    pub frame_ms: f64,
    /// The longest that physics and rules may take in a frame, in milliseconds.
    pub physics_ms: f64,
    /// Triangles on screen, on the lowest tier.
    pub triangles: f64,
    /// Draw calls in a frame, on the lowest tier.
    pub draw_calls: f64,
    /// Memory of the game, in megabytes.
    pub memory_mb: f64,
}

impl Budgets {
    /// The budgets of this version on `platform`, the name of a column of the page.
    ///
    /// # Errors
    ///
    /// When the page has no such column, or no longer holds a limit in the form this module reads.
    pub fn read(platform: &str) -> Result<Self, BudgetError> {
        Self::from_page(PAGE, platform)
    }

    fn from_page(page: &str, platform: &str) -> Result<Self, BudgetError> {
        let limit = |row, unit| limit(page, platform, row, unit);
        Ok(Self {
            frame_ms: limit("Frame time", " of ms")?,
            physics_ms: limit("Physics and rules", " of ms")?,
            triangles: limit("Triangles on screen", "")?,
            draw_calls: limit("Draw calls", "")?,
            memory_mb: limit("Memory", " of MB")?,
        })
    }
}

/// The number that starts the cell of `row` under `platform`, when the right unit follows it.
fn limit(
    page: &str,
    platform: &str,
    row: &'static str,
    unit: &'static str,
) -> Result<f64, BudgetError> {
    let mut lines = page.lines().map(|line| line.split('|').map(str::trim).collect::<Vec<_>>());
    let column = lines
        .find(|cells| cells.get(1) == Some(&"Budget"))
        .and_then(|cells| cells.iter().position(|cell| cell.eq_ignore_ascii_case(platform)));
    let cell = column.and_then(|column| {
        lines.find(|cells| cells.get(1) == Some(&row)).and_then(|cells| cells.get(column).copied())
    });
    let mut words = cell.unwrap_or_default().split_whitespace();
    let number = words.next().and_then(|number| number.replace(',', "").parse().ok());
    let wanted = unit.trim_start_matches(" of ");
    match number {
        Some(number) if wanted.is_empty() || words.next() == Some(wanted) => Ok(number),
        _ => Err(BudgetError { platform: platform.to_owned(), row, unit }),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const EXAMPLE: &str = "
| Other | Phone |
|---|---|
| Memory | 1 MB |

| Budget | Computer | Phone | Measured by |
|---|---|---|---|
| Frame time | 20.5 ms | 21 ms | a |
| Physics and rules | 4 ms | 5 ms | a |
| Triangles on screen | 70,000 | 7,000 | a |
| Draw calls | 120 | 12 | a |
| Memory | 500 MB | 50 MB | a |
";

    #[test]
    fn every_limit_is_read_from_the_column_of_the_platform() {
        let computer = Budgets {
            frame_ms: 20.5,
            physics_ms: 4.0,
            triangles: 70_000.0,
            draw_calls: 120.0,
            memory_mb: 500.0,
        };
        let phone = Budgets {
            frame_ms: 21.0,
            physics_ms: 5.0,
            triangles: 7_000.0,
            draw_calls: 12.0,
            memory_mb: 50.0,
        };
        assert_eq!(Budgets::from_page(EXAMPLE, "computer"), Ok(computer));
        assert_eq!(Budgets::from_page(EXAMPLE, "phone"), Ok(phone));
    }

    #[test]
    fn the_real_page_can_be_read_for_every_platform() {
        for platform in ["computer", "phone", "browser", this_platform()] {
            assert!(Budgets::read(platform).is_ok(), "{:?}", Budgets::read(platform));
        }
    }

    fn refusal(row: &'static str, unit: &'static str) -> Result<Budgets, BudgetError> {
        Err(BudgetError { platform: "computer".into(), row, unit })
    }

    #[test]
    fn a_limit_that_starts_with_another_number_is_refused() {
        let page = EXAMPLE.replace("20.5 ms", "99% under 20.5 ms");
        assert_eq!(Budgets::from_page(&page, "computer"), refusal("Frame time", " of ms"));
    }

    #[test]
    fn a_missing_row_or_platform_is_refused() {
        let page = EXAMPLE.replace("| Memory | 500", "| Heap | 500");
        assert_eq!(Budgets::from_page(&page, "computer"), refusal("Memory", " of MB"));
        assert!(Budgets::from_page(EXAMPLE, "browser").is_err());
    }
}
