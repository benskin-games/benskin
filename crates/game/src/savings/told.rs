//! What the last clients say about the driver, as a line of the savings.

use benskin_sim::standards::Record;

/// The record of a driver, in hundredths.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) struct Told(u8);

impl Default for Told {
    fn default() -> Self {
        Self::of(Record::default())
    }
}

impl Told {
    pub(super) fn of(record: Record) -> Self {
        Self((record.share() * 100.0).round() as u8)
    }

    pub(super) fn record(self) -> Record {
        Record::of(f32::from(self.0) / 100.0)
    }

    /// The line of the savings. A new driver has none.
    pub(super) fn to_text(self) -> String {
        if self == Self::default() { String::new() } else { format!("driving {}\n", self.0) }
    }

    /// Reads what follows the first word. A damaged line means a new driver.
    pub(super) fn from_text(text: &str) -> Self {
        text.parse().map_or_else(|_| Self::default(), |told: u8| Self(told.min(100)))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_record_comes_back_and_a_damaged_line_is_a_new_driver() {
        let told = Told::of(Record::of(0.83));
        let line = told.to_text();
        assert_eq!(Told::from_text(line.trim_end().strip_prefix("driving ").unwrap()), told);
        assert_eq!(Told::from_text("good"), Told::default());
        assert_eq!(Told::from_text("250").record(), Record::of(1.0));
        assert_eq!(Told::default().record(), Record::default());
    }
}
