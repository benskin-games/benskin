//! The report as a table.

use super::{NOT_MEASURED, Report};

impl Report {
    /// The report as a short table.
    #[must_use]
    pub fn table(&self) -> String {
        let doubts = self.doubts();
        let mut lines = vec![format!("Bench of \"{}\", commit {}", self.scene, self.commit)];
        let graphics = self.graphics.as_ref().map(|graphics| {
            format!("{} ({}), {}", graphics.chip, graphics.kind.name(), graphics.api)
        });
        lines.push(format!("Graphics chip: {}", graphics.as_deref().unwrap_or(NOT_MEASURED)));
        let pixels = self.resolution.map(|[width, height]| format!("{width}x{height}"));
        lines.push(format!(
            "Pixels: {}, platform: {}, quality tier: {}, refresh limit: {}",
            pixels.as_deref().unwrap_or(NOT_MEASURED),
            self.platform,
            self.tier_name(),
            self.refresh_limit_state()
        ));
        lines.push(format!(
            "{} frames in {:.1} s, after {:.1} s of warm-up",
            self.frames, self.measured_s, self.warm_up_s
        ));
        lines.extend(self.notes.iter().map(|note| format!("Note: {note}")));
        lines.extend(doubts.iter().map(|doubt| format!("NOT A RESULT: {doubt}")));

        lines.push("| Measure | Value | Limit | Verdict |".into());
        lines.push("|---|---|---|---|".into());
        let judged = doubts.is_empty();
        let lowest = judged && self.quality_tier.as_ref().is_some_and(|tier| tier.lowest);
        let frame = self.frame_ms;
        let physics = self.physics_ms;
        let budgets = self.budgets;
        lines.extend([
            free_row("Loading", Some(self.loading_s), " s"),
            free_row("Frame, median", frame.map(|frame| frame.median), " ms"),
            row(
                "Frame, 99th percentile",
                frame.map(|frame| frame.p99),
                " ms",
                budgets.frame_ms,
                judged,
            ),
            free_row("Frame, worst", frame.map(|frame| frame.worst), " ms"),
            free_row(&format!("Frames over {} ms", budgets.frame_ms), self.over_limit_percent, "%"),
            free_row("Physics, median", physics.map(|physics| physics.median), " ms"),
            row(
                "Physics, 99th percentile",
                physics.map(|physics| physics.p99),
                " ms",
                budgets.physics_ms,
                judged,
            ),
            row(
                "Triangles, most",
                self.triangles.map(|triangles| triangles.worst),
                "",
                budgets.triangles,
                lowest,
            ),
            row(
                "Draw calls, most",
                self.draw_calls.map(|calls| calls.worst),
                "",
                budgets.draw_calls,
                lowest,
            ),
            row("Memory, peak", self.memory_mb, " MB", budgets.memory_mb, judged),
        ]);
        lines.join("\n")
    }
}

fn free_row(name: &str, value: Option<f64>, unit: &str) -> String {
    format!("| {name} | {} | | |", with_unit(value, unit))
}

fn row(name: &str, value: Option<f64>, unit: &str, limit: f64, judged: bool) -> String {
    let verdict = match value {
        Some(value) if judged => {
            if value <= limit {
                "holds"
            } else {
                "OVER"
            }
        }
        _ => "-",
    };
    format!("| {name} | {} | {limit}{unit} | {verdict} |", with_unit(value, unit))
}

fn with_unit(value: Option<f64>, unit: &str) -> String {
    value.map_or_else(
        || NOT_MEASURED.to_owned(),
        |value| format!("{}{unit}", (value * 100.0).round() / 100.0),
    )
}
