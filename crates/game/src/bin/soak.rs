//! Rides the bots for hours without a window, and prints what went wrong.

use std::process::ExitCode;

use benskin::soak::{FRAMES_PER_HOUR, exit_code, memory_note, ride};

fn usage() -> ExitCode {
    eprintln!("usage: soak [seed] [hours], both whole numbers, hours above zero");
    ExitCode::FAILURE
}

fn main() -> ExitCode {
    let mut args = std::env::args().skip(1);
    let seed = match args.next() {
        None => 1,
        Some(text) => match text.parse::<u64>() {
            Ok(seed) => seed,
            Err(_) => return usage(),
        },
    };
    let hours = match args.next() {
        None => 8,
        Some(text) => match text.parse::<u64>() {
            Ok(hours) => hours,
            Err(_) => return usage(),
        },
    };
    if hours == 0 {
        return usage();
    }
    println!(
        "seed {seed}, {hours} hour(s). Replay with: cargo run --profile play -p benskin --bin soak -- {seed} {hours}"
    );
    let report = ride(seed, hours * FRAMES_PER_HOUR);
    for &(hour, bytes) in &report.memory {
        println!("hour {hour}: {bytes} bytes");
    }
    if let Some(note) = memory_note(hours) {
        println!("{hours} hour(s): {note}");
    }
    for &(hour, count) in &report.entities {
        println!("hour {hour}: {count} entities");
    }
    if report.lost {
        println!("the bike was lost: the checks stopped before the end");
    }
    if report.clean() {
        println!("soak: no problem in {} frames, seed {seed}", report.frames);
    } else {
        for problem in &report.problems {
            eprintln!("soak: {problem}");
        }
        eprintln!("soak: {} problem(s), seed {seed}", report.problems.len());
    }
    exit_code(&report)
}
