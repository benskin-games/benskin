//! The report as JSON.

use super::{NOT_MEASURED, Report};
use crate::stats::Summary;

/// Changes when a field of the JSON changes its name or its meaning.
const SCHEMA: u32 = 1;

impl Report {
    /// The report as one line of JSON.
    #[must_use]
    pub fn json(&self) -> String {
        let doubts = self.doubts();
        let graphics = self.graphics.as_ref().map_or_else(
            || text(NOT_MEASURED),
            |graphics| {
                object(&[
                    ("chip", text(&graphics.chip)),
                    ("kind", text(graphics.kind.name())),
                    ("api", text(&graphics.api)),
                    ("driver", text(&graphics.driver)),
                ])
            },
        );
        let resolution = self
            .resolution
            .map_or_else(|| text(NOT_MEASURED), |[width, height]| format!("[{width},{height}]"));
        let budgets = object(&[
            ("frame_ms", number(self.budgets.frame_ms)),
            ("physics_ms", number(self.budgets.physics_ms)),
            ("triangles", number(self.budgets.triangles)),
            ("draw_calls", number(self.budgets.draw_calls)),
            ("memory_mb", number(self.budgets.memory_mb)),
        ]);
        object(&[
            ("schema", SCHEMA.to_string()),
            ("scene", text(&self.scene)),
            ("notes", list(&self.notes)),
            ("seed", self.seed.map_or_else(|| text("none"), |seed| seed.to_string())),
            ("path", self.path.map_or_else(|| text("none"), |path| text(&format!("{path:016x}")))),
            ("commit", text(&self.commit)),
            ("build", text(if self.optimised { "optimised" } else { "not optimised" })),
            ("is_result", doubts.is_empty().to_string()),
            ("doubts", list(&doubts)),
            ("system", text(&self.system)),
            ("processor", text(self.processor.as_deref().unwrap_or("unknown"))),
            ("graphics", graphics),
            ("resolution", resolution),
            ("platform", text(&self.platform)),
            ("quality_tier", text(self.tier_name())),
            ("refresh_limit", text(self.refresh_limit_state())),
            ("slowed_by_ms", number(self.slowed_by_ms)),
            ("loading_s", number(self.loading_s)),
            ("warm_up_s", number(self.warm_up_s)),
            ("measured_s", number(self.measured_s)),
            ("frames", self.frames.to_string()),
            ("frame_ms", summary(self.frame_ms)),
            ("over_limit_percent", measured(self.over_limit_percent)),
            ("physics_ms", summary(self.physics_ms)),
            ("triangles", summary(self.triangles)),
            ("draw_calls", summary(self.draw_calls)),
            ("memory_mb", measured(self.memory_mb)),
            ("budgets", budgets),
        ])
    }
}

/// Three decimals: a microsecond, for a time in milliseconds.
fn number(value: f64) -> String {
    ((value * 1_000.0).round() / 1_000.0).to_string()
}

fn measured(value: Option<f64>) -> String {
    value.map_or_else(|| text(NOT_MEASURED), number)
}

fn summary(value: Option<Summary>) -> String {
    value.map_or_else(
        || text(NOT_MEASURED),
        |summary| {
            object(&[
                ("median", number(summary.median)),
                ("p99", number(summary.p99)),
                ("worst", number(summary.worst)),
            ])
        },
    )
}

fn object(fields: &[(&str, String)]) -> String {
    let fields: Vec<String> =
        fields.iter().map(|(name, value)| format!("{}:{value}", text(name))).collect();
    format!("{{{}}}", fields.join(","))
}

fn list(lines: &[String]) -> String {
    let lines: Vec<String> = lines.iter().map(|line| text(line)).collect();
    format!("[{}]", lines.join(","))
}

fn text(value: &str) -> String {
    let mut quoted = String::from("\"");
    for letter in value.chars() {
        match letter {
            '"' => quoted.push_str("\\\""),
            '\\' => quoted.push_str("\\\\"),
            '\n' => quoted.push_str("\\n"),
            control if control.is_control() => {
                quoted.push_str(&format!("\\u{:04x}", u32::from(control)));
            }
            other => quoted.push(other),
        }
    }
    quoted.push('"');
    quoted
}
