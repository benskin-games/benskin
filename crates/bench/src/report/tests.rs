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
