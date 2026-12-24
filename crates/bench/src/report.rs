//! What a run found, as a table for people and as JSON to compare runs.

use crate::{budget::Budgets, stats::Summary};

/// Stands for every number this system could not give.
pub const NOT_MEASURED: &str = "not measured";

/// Changes when a field of the JSON changes its name or its meaning.
const SCHEMA: u32 = 1;

/// What draws the picture.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ChipKind {
    /// A graphics chip.
    Real,
    /// The processor pretends to be a graphics chip.
    Software,
    /// The system does not say, as some browsers do.
    Unknown,
}

impl ChipKind {
    fn name(self) -> &'static str {
        match self {
            Self::Real => "real",
            Self::Software => "software",
            Self::Unknown => "unknown",
        }
    }
}

/// The graphics chip and how the game talks to it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Graphics {
    /// The name the driver gives.
    pub chip: String,
    /// Whether the chip is real.
    pub kind: ChipKind,
    /// Vulkan, OpenGL, Metal and so on.
    pub api: String,
    /// The driver and its version.
    pub driver: String,
}

/// The quality tier of a run.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct QualityTier {
    /// The name of the tier.
    pub name: String,
    /// Whether the budgets for the lowest tier apply.
    pub lowest: bool,
}

/// Everything a run found.
#[derive(Debug, Clone, PartialEq)]
pub struct Report {
    /// The scene that was measured.
    pub scene: String,
    /// What a reader must know about the scene.
    pub notes: Vec<String>,
    /// The seed of the ride.
    pub seed: Option<u64>,
    /// A digest of the path. Two runs with the same digest rode the same way.
    pub path: Option<u64>,
    /// The commit that was built.
    pub commit: String,
    /// Whether the compiler optimised the build.
    pub optimised: bool,
    /// The operating system and the kind of processor.
    pub system: String,
    /// The name of the processor.
    pub processor: Option<String>,
    /// The graphics chip, when there is one.
    pub graphics: Option<Graphics>,
    /// Width and height of the picture, in pixels.
    pub resolution: Option<[u32; 2]>,
    /// Whose budgets judge the run.
    pub platform: String,
    /// The quality tier, when the scene has one.
    pub quality_tier: Option<QualityTier>,
    /// Whether the run asked to wait for the screen.
    pub refresh_limit: bool,
    /// Whether the frames kept the pace of the screen without being asked.
    pub follows_the_screen: bool,
    /// How much each frame was slowed down on purpose, in milliseconds.
    pub slowed_by_ms: f64,
    /// From the start of the program to the first complete frame, in seconds.
    pub loading_s: f64,
    /// What was ridden and ignored after loading, in seconds.
    pub warm_up_s: f64,
    /// How long the measured part lasted, in seconds.
    pub measured_s: f64,
    /// How many frames were measured.
    pub frames: usize,
    /// Frame times, in milliseconds.
    pub frame_ms: Option<Summary>,
    /// Share of frames over the limit, in percent.
    pub over_limit_percent: Option<f64>,
    /// Physics and rules, in milliseconds, over the frames that ran them.
    pub physics_ms: Option<Summary>,
    /// Triangles sent for the picture.
    pub triangles: Option<Summary>,
    /// Draw calls for meshes, shadows included.
    pub draw_calls: Option<Summary>,
    /// The most memory the program held, in megabytes.
    pub memory_mb: Option<f64>,
    /// The limits this version must hold.
    pub budgets: Budgets,
}

impl Report {
    /// Why these numbers must not be read as a result. Empty when they may.
    #[must_use]
    pub fn doubts(&self) -> Vec<String> {
        let mut doubts = Vec::new();
        match self.graphics.as_ref().map(|graphics| graphics.kind) {
            Some(ChipKind::Real) => {}
            Some(ChipKind::Software) => doubts
                .push("the graphics chip is software: the processor draws the picture".to_owned()),
            Some(ChipKind::Unknown) => {
                doubts.push("the system does not say if the graphics chip is real".to_owned());
            }
            None => doubts.push("nothing was drawn".to_owned()),
        }
        if !self.optimised {
            doubts.push("the build is not optimised".to_owned());
        }
        if self.slowed_by_ms > 0.0 {
            doubts.push(format!("each frame was slowed down by {} ms", self.slowed_by_ms));
        }
        if self.follows_the_screen {
            doubts.push(
                "the frames keep the pace of the screen: the refresh limit may still be on"
                    .to_owned(),
            );
        }
        doubts
    }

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

    fn tier_name(&self) -> &str {
        self.quality_tier.as_ref().map_or("none", |tier| &tier.name)
    }

    fn refresh_limit_state(&self) -> &'static str {
        match (self.refresh_limit, self.follows_the_screen) {
            (true, _) => "on",
            (false, true) => "off, but the frames keep the pace of the screen",
            (false, false) => "off",
        }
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

#[cfg(test)]
mod tests {
    use super::*;

    fn report() -> Report {
        Report {
            scene: "street".into(),
            notes: vec!["no chase".into()],
            seed: Some(16),
            path: Some(0xabc),
            commit: "1234567890abcdef".into(),
            optimised: true,
            system: "linux x86_64".into(),
            processor: None,
            graphics: Some(Graphics {
                chip: "Test \"9000\"".into(),
                kind: ChipKind::Real,
                api: "Vulkan".into(),
                driver: "test 1.2".into(),
            }),
            resolution: Some([1280, 720]),
            platform: "phone".into(),
            quality_tier: Some(QualityTier { name: "low".into(), lowest: true }),
            refresh_limit: false,
            follows_the_screen: false,
            slowed_by_ms: 0.0,
            loading_s: 1.5,
            warm_up_s: 5.0,
            measured_s: 120.0,
            frames: 12_000,
            frame_ms: Some(Summary { median: 9.5, p99: 12.25, worst: 40.0 }),
            over_limit_percent: Some(0.5),
            physics_ms: Some(Summary { median: 0.5, p99: 3.5, worst: 6.0 }),
            triangles: Some(Summary { median: 900.0, p99: 1_000.0, worst: 1_100.0 }),
            draw_calls: Some(Summary { median: 6.0, p99: 7.0, worst: 8.0 }),
            memory_mb: None,
            budgets: Budgets {
                frame_ms: 16.7,
                physics_ms: 3.0,
                triangles: 60_000.0,
                draw_calls: 100.0,
                memory_mb: 400.0,
            },
        }
    }

    fn on_software() -> Report {
        let mut report = report();
        if let Some(graphics) = &mut report.graphics {
            graphics.kind = ChipKind::Software;
        }
        report
    }

    fn row<'a>(table: &'a str, name: &str) -> &'a str {
        table.lines().find(|line| line.starts_with(&format!("| {name} |"))).unwrap_or_default()
    }

    #[test]
    fn json_holds_the_frame_times() {
        let json = report().json();
        let expected = r#""frame_ms":{"median":9.5,"p99":12.25,"worst":40}"#;
        assert!(json.contains(expected), "{json}");
    }

    #[test]
    fn json_says_not_measured_for_a_missing_number() {
        let json = report().json();
        assert!(json.contains(r#""memory_mb":"not measured""#), "{json}");
    }

    #[test]
    fn json_escapes_what_a_driver_may_write() {
        let mut report = report();
        if let Some(graphics) = &mut report.graphics {
            graphics.driver = "a\\b\n\u{1}".into();
        }
        let json = report.json();
        assert!(json.contains(r#""chip":"Test \"9000\"""#), "{json}");
        assert!(json.contains(r#""driver":"a\\b\n\u0001""#), "{json}");
    }

    #[test]
    fn json_is_one_line_that_the_android_log_does_not_cut() {
        let json = report().json();
        assert!(!json.contains('\n') && json.len() < 3_000, "{} bytes", json.len());
    }

    #[test]
    fn a_clean_run_on_a_real_chip_leaves_no_doubt() {
        assert_eq!(report().doubts(), Vec::<String>::new());
    }

    #[test]
    fn a_software_chip_is_never_a_result() {
        let report = on_software();
        assert_eq!(report.doubts().len(), 1);
        assert!(report.table().contains("NOT A RESULT"), "{}", report.table());
        assert!(report.json().contains(r#""is_result":false"#), "{}", report.json());
    }

    #[test]
    fn an_unknown_or_missing_chip_is_never_a_result() {
        let mut unknown = report();
        if let Some(graphics) = &mut unknown.graphics {
            graphics.kind = ChipKind::Unknown;
        }
        let missing = Report { graphics: None, ..report() };
        assert_eq!((unknown.doubts().len(), missing.doubts().len()), (1, 1));
    }

    #[test]
    fn a_slow_build_a_slowed_game_and_a_paced_screen_each_raise_a_doubt() {
        let report =
            Report { optimised: false, slowed_by_ms: 5.0, follows_the_screen: true, ..report() };
        assert_eq!(report.doubts().len(), 3, "{:?}", report.doubts());
    }

    #[test]
    fn the_table_says_which_budget_holds() {
        let table = report().table();
        assert!(row(&table, "Frame, 99th percentile").ends_with("| 16.7 ms | holds |"), "{table}");
        assert!(row(&table, "Physics, 99th percentile").ends_with("| 3 ms | OVER |"), "{table}");
    }

    #[test]
    fn the_table_gives_no_verdict_without_a_number() {
        let table = report().table();
        assert_eq!(row(&table, "Memory, peak"), "| Memory, peak | not measured | 400 MB | - |");
    }

    #[test]
    fn the_table_gives_no_verdict_on_a_software_chip() {
        let table = on_software().table();
        assert!(!table.contains("holds") && !table.contains("OVER"), "{table}");
    }

    #[test]
    fn the_limits_of_the_lowest_tier_judge_no_other_tier() {
        let report = Report { quality_tier: None, ..report() };
        let table = report.table();
        assert!(row(&table, "Draw calls, most").ends_with("| 100 | - |"), "{table}");
    }

    #[test]
    fn the_table_guesses_no_picture() {
        let table = Report { resolution: None, graphics: None, ..report() }.table();
        assert!(table.contains("Graphics chip: not measured"), "{table}");
        assert!(table.contains("Pixels: not measured"), "{table}");
    }

    #[test]
    fn the_table_repeats_the_notes_of_the_scene() {
        assert!(report().table().contains("no chase"));
    }
}
