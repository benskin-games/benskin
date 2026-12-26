//! What the game keeps about each map, in one text.

use std::collections::BTreeMap;

use super::Region;

/// This word and the key of a map stand before what the game keeps about that map.
const HEADING: &str = "map ";

/// One text for each map. The one of the large town comes first and has no heading: the texts of
/// players from before there were other maps have none either.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Texts {
    /// By the key of the map. It may be a map that only a newer version of the game knows.
    parts: BTreeMap<String, String>,
}

impl Texts {
    /// Takes the parts of a text apart.
    #[must_use]
    pub fn from_text(text: &str) -> Self {
        let mut texts = Self::default();
        let mut key = Region::LargeTown.key();
        for line in text.lines() {
            if let Some(next) = line.strip_prefix(HEADING) {
                key = next.trim();
                continue;
            }
            let part = texts.parts.entry(key.into()).or_default();
            part.push_str(line);
            part.push('\n');
        }
        texts
    }

    /// What the game keeps about this map.
    #[must_use]
    pub fn of(&self, region: Region) -> &str {
        self.parts.get(region.key()).map_or("", String::as_str)
    }

    /// Replaces what the game keeps about this map. The text has whole lines.
    #[must_use]
    pub fn with(mut self, region: Region, text: &str) -> Self {
        self.parts.insert(region.key().into(), text.into());
        self
    }

    /// Changes what the game keeps about each map, also about one that only a newer version knows.
    pub fn change(&mut self, change: impl Fn(&str) -> String) {
        self.parts.values_mut().for_each(|text| *text = change(text));
    }

    /// All of it in one text.
    #[must_use]
    pub fn to_text(&self) -> String {
        let first = Region::LargeTown.key();
        let others = self.parts.iter().filter(|(key, text)| *key != first && !text.is_empty());
        let others = others.map(|(key, text)| format!("{HEADING}{key}\n{text}"));
        std::iter::once(self.of(Region::LargeTown).into()).chain(others).collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_text_without_a_heading_is_about_the_large_town() {
        let texts = Texts::from_text("yard 1 2\nridden 3 4\n");
        assert_eq!(texts.of(Region::LargeTown), "yard 1 2\nridden 3 4\n");
        assert_eq!(texts.of(Region::MarketTown), "");
    }

    #[test]
    fn what_changes_for_one_map_leaves_the_others_as_they_were() {
        let before = "ridden 3 4\nmap a-later-map\nridden 9 9\nmap market-town\nridden 5 6\n";
        let after = Texts::from_text(before).with(Region::MarketTown, "ridden 7 8\n").to_text();
        assert_eq!(after, before.replace("5 6", "7 8"));
        assert_eq!(Texts::from_text(&after).to_text(), after);
    }
}
