//! The limits, read from the page people read: `docs/reference/budgets.md`.

/// The one place that holds the budgets.
const PAGE: &str = include_str!("../../../docs/reference/budgets.md");

/// Why the budgets page was refused.
#[derive(Debug, thiserror::Error, PartialEq, Eq)]
#[error("docs/reference/budgets.md: the limit of \"{row}\" must start with a number{unit}")]
pub struct BudgetError {
    row: &'static str,
    unit: &'static str,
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
    /// The budgets of this version.
    ///
    /// # Errors
    ///
    /// When the page no longer holds a limit in the form this module reads.
    pub fn read() -> Result<Self, BudgetError> {
        Self::from_page(PAGE)
    }

    fn from_page(page: &str) -> Result<Self, BudgetError> {
        Ok(Self {
            frame_ms: limit(page, "Frame time", " of ms")?,
            physics_ms: limit(page, "Physics and rules", " of ms")?,
            triangles: limit(page, "Triangles on screen", "")?,
            draw_calls: limit(page, "Draw calls", "")?,
            memory_mb: limit(page, "Memory", " of MB")?,
        })
    }
}

/// The number that starts the second cell of `row`, when the right unit follows it.
fn limit(page: &str, row: &'static str, unit: &'static str) -> Result<f64, BudgetError> {
    let error = BudgetError { row, unit };
    let cells = page.lines().map(|line| line.split('|').map(str::trim).collect::<Vec<_>>());
    let cell =
        cells.filter(|cells| cells.get(1) == Some(&row)).find_map(|cells| cells.get(2).copied());
    let mut words = cell.unwrap_or_default().split_whitespace();
    let number = words.next().and_then(|number| number.replace(',', "").parse().ok());
    let wanted = unit.trim_start_matches(" of ");
    match number {
        Some(number) if wanted.is_empty() || words.next() == Some(wanted) => Ok(number),
        _ => Err(error),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const EXAMPLE: &str = "
| Budget | Limit | Measured by |
|---|---|---|
| Frame time | 20.5 ms or less for 99% of frames | a |
| Physics and rules | 4 ms of each frame | a |
| Triangles on screen | 70,000 on the lowest tier | a |
| Draw calls | 120 on the lowest tier | a |
| Memory | 500 MB | a |
";

    #[test]
    fn every_limit_is_read_from_the_table() {
        let expected = Budgets {
            frame_ms: 20.5,
            physics_ms: 4.0,
            triangles: 70_000.0,
            draw_calls: 120.0,
            memory_mb: 500.0,
        };
        assert_eq!(Budgets::from_page(EXAMPLE), Ok(expected));
    }

    #[test]
    fn the_real_page_can_be_read() {
        assert!(Budgets::read().is_ok(), "{:?}", Budgets::read());
    }

    #[test]
    fn a_limit_that_starts_with_another_number_is_refused() {
        let page = EXAMPLE.replace("20.5 ms or less for 99% of frames", "99% under 20.5 ms");
        assert_eq!(
            Budgets::from_page(&page),
            Err(BudgetError { row: "Frame time", unit: " of ms" })
        );
    }

    #[test]
    fn a_missing_row_is_refused() {
        let page = EXAMPLE.replace("| Memory |", "| Heap |");
        assert_eq!(Budgets::from_page(&page), Err(BudgetError { row: "Memory", unit: " of MB" }));
    }
}
