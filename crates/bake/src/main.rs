//! `benskin-bake`: the command that prepares textures for streaming.

use std::{path::Path, process::ExitCode};

use benskin_bake::{
    Format, SMALLEST, sample,
    tree::{Written, bake_tree, write_png},
};

const USAGE: &str = "\
Usage:
  benskin-bake bake <originals> <out> [--formats bc7,etc2,rgba8] [--recipes <folder>] [--largest <size>]
      Turns each <originals>/<model>.png into <out>/<format>/<model>/<size>.ktx2.
      With --largest, no model goes over that size: 512 for a phone package.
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
            let cap = flag(&flags, "--largest").map(size).transpose()?;
            let written = bake_tree(Path::new(originals), Path::new(out), &formats, recipes, cap)
                .map_err(|error| error.to_string())?;
            print!("{}", report(&written, &formats));
            Ok(())
        }
        ["sample", folder, count, rest @ ..] => {
            let count: u32 =
                count.parse().map_err(|_| format!("{count} is not a count\n{USAGE}"))?;
            let size = rest.first().map_or(Ok(2048), |text| size(text))?;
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

/// A size in pixels: a power of two, at least the size that is always loaded.
fn size(text: &str) -> Result<u32, String> {
    text.parse::<u32>().ok().filter(|size| size.is_power_of_two() && *size >= SMALLEST).ok_or_else(
        || format!("{text} is not a size: use a power of two, {SMALLEST} or more\n{USAGE}"),
    )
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn size_reads_a_power_of_two() {
        assert_eq!(size("512"), Ok(512));
    }

    #[test]
    fn size_under_the_smallest_is_refused() {
        assert!(size("32").is_err());
    }

    #[test]
    fn size_that_is_not_a_power_of_two_is_refused() {
        assert!(size("500").is_err());
    }

    #[test]
    fn bake_with_a_bad_largest_size_writes_nothing() {
        let arguments = ["bake", "nowhere", "nowhere-out", "--largest", "500"].map(String::from);
        assert!(run(&arguments).is_err_and(|message| message.contains("500 is not a size")));
    }

    #[test]
    fn flag_without_a_value_is_refused() {
        let arguments = ["bake", "a", "b", "--largest"].map(String::from);
        assert!(run(&arguments).is_err_and(|message| message.contains("--largest needs a value")));
    }
}
