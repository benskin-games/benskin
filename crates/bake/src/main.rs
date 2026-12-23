//! `benskin-bake`: the command that prepares textures for streaming.

use std::{path::Path, process::ExitCode};

use benskin_bake::{
    Format, sample,
    tree::{Written, bake_tree, write_png},
};

const USAGE: &str = "\
Usage:
  benskin-bake bake <originals> <out> [--formats bc7,etc2,rgba8] [--recipes <folder>]
      Turns each <originals>/<model>.png into <out>/<format>/<model>/<size>.ktx2.
  benskin-bake sample <folder> <count> [<size>]
      Writes <count> test textures of <size> px, 2048 by default.";

fn main() -> ExitCode {
    let arguments: Vec<String> = std::env::args().skip(1).collect();
    match run(&arguments) {
        Ok(()) => ExitCode::SUCCESS,
        Err(message) => {
            eprintln!("{message}");
            ExitCode::FAILURE
        }
    }
}

fn run(arguments: &[String]) -> Result<(), String> {
    let (flags, places) = split(arguments)?;
    match places.as_slice() {
        ["bake", originals, out] => {
            let formats = formats(flag(&flags, "--formats").unwrap_or("bc7,etc2"))?;
            let recipes = flag(&flags, "--recipes").map(Path::new);
            let written = bake_tree(Path::new(originals), Path::new(out), &formats, recipes, None)
                .map_err(|error| error.to_string())?;
            print!("{}", report(&written, &formats));
            Ok(())
        }
        ["sample", folder, count, rest @ ..] => {
            let count: u32 =
                count.parse().map_err(|_| format!("{count} is not a count\n{USAGE}"))?;
            let size = rest.first().map_or(Ok(2048), |size| size.parse::<u32>());
            let size = size.ok().filter(|size| size.is_power_of_two()).ok_or(USAGE)?;
            std::fs::create_dir_all(folder).map_err(|error| format!("{folder}: {error}"))?;
            for index in 0..count {
                let path = Path::new(folder).join(format!("sample-{index:02}.png"));
                write_png(&path, &sample::texture(index, size))
                    .map_err(|error| error.to_string())?;
            }
            Ok(())
        }
        _ => Err(USAGE.to_owned()),
    }
}

/// Each `--name` with its value.
type Flags<'a> = Vec<(&'a str, &'a str)>;

/// Separates `--name value` pairs from the other arguments.
fn split(arguments: &[String]) -> Result<(Flags<'_>, Vec<&str>), String> {
    let mut flags = Vec::new();
    let mut places = Vec::new();
    let mut arguments = arguments.iter().map(String::as_str);
    while let Some(argument) = arguments.next() {
        if argument.starts_with("--") {
            let value =
                arguments.next().ok_or_else(|| format!("{argument} needs a value\n{USAGE}"))?;
            flags.push((argument, value));
        } else {
            places.push(argument);
        }
    }
    Ok((flags, places))
}

fn flag<'a>(flags: &[(&str, &'a str)], name: &str) -> Option<&'a str> {
    flags.iter().find(|(flag, _)| *flag == name).map(|(_, value)| *value)
}

fn formats(names: &str) -> Result<Vec<Format>, String> {
    names
        .split(',')
        .map(|name| {
            Format::from_name(name).ok_or_else(|| format!("{name} is not a format\n{USAGE}"))
        })
        .collect()
}

/// A table of what the game loads at the start, what it may load later, and the total.
fn report(written: &[Written], formats: &[Format]) -> String {
    let mut text = format!(
        "Baked {} textures.\n\n| Format | Always loaded | Loaded when close | Total |\n|---|---:|---:|---:|\n",
        written.len()
    );
    for (index, format) in formats.iter().enumerate() {
        let sizes = written.iter().filter_map(|model| model.bytes.get(index));
        let first: usize = sizes.clone().filter_map(|bytes| bytes.first()).sum();
        let total: usize = sizes.flatten().sum();
        text.push_str(&format!("| {} | {first} | {} | {total} |\n", format.name(), total - first));
    }
    text
}
