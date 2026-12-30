//! The command line of `just demo`: what it asks for, and the lists that it prints.

use std::{path::PathBuf, str::FromStr};

use benskin_sim::{
    bike_kind::BikeKind,
    parts::{Broken, Part},
    quality::{Platform, Quality},
    region::Region,
    shop::{Item, Kit},
    weather::Weather,
};

use super::{MODULES, Module, Scene, Unit, place};
use crate::{
    daylight::by_the_clock,
    savings::{item_name, part_name},
    smaller_picture::Sharpness,
};

mod picture;

use picture::Picture;

const OPTIONS: &str = "\
Options, after the unit:
  --hour 20.5          The hour, from 0 to 24
  --weather rain       dry, sun or rain. It stays
  --map mountain-town  Another map than the large town
  --nights 7           So many nights have changed the town
  --at market          Start at a unit of `place`, or at 0,160,0,20: x and z, then where to look
  --speed 40           The bike rides off by itself, in km/h
  --broken seat,wheel  Parts that are broken
  --kit umbrella       Things on the bike: umbrella, padlock, finish, trail-bike, scooter,
                       giant, keke, cargo
  --bike trail         The bike of the player: taxi, trail, scooter, giant, keke
                       or cargo
  --money 500          The cash of the driver, in FCFA
  --busy               Everybody of a normal game is in the street too
  --tier low           low, medium or high
  --platform phone     Draw what this tier draws there: phone or computer
  --sharpness 75       Draw the street with fewer pixels on a computer: 100, 85, 75, 67 or 50
  --picture out.png    Take a picture after some seconds, then stop
  --after 6            How many seconds
  --branch name        Try another branch, or a pull request: --branch 304
Keys: N goes to the next weather of `weather day`, and H to the next hour.";

/// What the command line asks for.
pub(super) enum Command {
    /// Print this.
    Tell(String),
    /// Start the game at this unit.
    Show { name: String, unit: &'static Unit, options: Options },
}

/// What the options change. An option that is not there leaves the choice of the unit.
#[derive(Debug, Default, PartialEq)]
pub(super) struct Options {
    hour: Option<f32>,
    weather: Option<Weather>,
    pub(super) map: Option<Region>,
    nights: Option<u32>,
    at: Option<String>,
    speed: Option<f32>,
    broken: Option<Broken>,
    kit: Option<Kit>,
    bike: Option<BikeKind>,
    money: Option<i64>,
    busy: bool,
    pub(super) tier: Option<Quality>,
    pub(super) platform: Option<Platform>,
    pub(super) sharpness: Option<Sharpness>,
    pub(super) picture: Option<Picture>,
}

/// Reads the words after `just demo`.
pub(super) fn read(words: &[String]) -> Result<Command, String> {
    let is_help = |word: &String| ["--help", "-h", "help"].contains(&word.as_str());
    let Some((module, words)) = words.split_first().filter(|(first, _)| !is_help(first)) else {
        return Ok(Command::Tell(everything()));
    };
    let module = MODULES
        .iter()
        .find(|it| it.name == module)
        .ok_or_else(|| format!("There is no module {module}.\n\n{}", everything()))?;
    let Some((unit, words)) = words.split_first().filter(|(first, _)| !is_help(first)) else {
        return Ok(Command::Tell(units_of(module)));
    };
    let unit = find(module, unit)
        .ok_or_else(|| format!("{} has no unit {unit}.\n\n{}", module.name, units_of(module)))?;
    let options = Options::read(words)?;
    Ok(Command::Show { name: format!("{} {}", module.name, unit.name), unit, options })
}

fn find(module: &'static Module, name: &str) -> Option<&'static Unit> {
    module.units.iter().find(|it| it.name == name)
}

fn everything() -> String {
    let mut text = String::from("just demo <module> <unit> <options>\n");
    for Module { name, what, units } in MODULES {
        let units: Vec<_> = units.iter().map(|unit| unit.name).collect();
        text += &format!("\n{name}: {what}\n  {}\n", units.join(", "));
    }
    format!("{text}\n{OPTIONS}")
}

fn units_of(module: &Module) -> String {
    let lines = module.units.iter().map(|unit| format!("  {:<14} {}", unit.name, unit.what));
    let lines: Vec<_> = lines.collect();
    format!("{}: {}\n{}\n\n{OPTIONS}", module.name, module.what, lines.join("\n"))
}

impl Options {
    fn read(words: &[String]) -> Result<Self, String> {
        let mut options = Self::default();
        let (mut picture, mut after) = (None, None);
        let mut words = words.iter();
        while let Some(option) = words.next() {
            if option == "--busy" {
                options.busy = true;
                continue;
            }
            let mut value = || words.next().ok_or_else(|| format!("{option} needs a value"));
            match option.as_str() {
                "--hour" => {
                    options.hour = by_the_clock(number(option, value()?, 0.0, 24.0)?);
                }
                "--weather" => options.weather = Some(weather(value()?)?),
                "--map" => options.map = Some(map(value()?)?),
                "--nights" => options.nights = Some(number(option, value()?, 0, 1_000)?),
                "--at" => options.at = Some(place_name(value()?)?),
                "--speed" => options.speed = Some(number(option, value()?, 1.0, 120.0)? / 3.6),
                "--broken" => options.broken = Some(broken(value()?)?),
                "--kit" => options.kit = Some(kit(value()?)?),
                "--bike" => {
                    let kind = BikeKind::named(value()?);
                    options.bike =
                        Some(kind.ok_or("--bike needs taxi, trail, scooter, giant or keke")?);
                }
                "--money" => {
                    options.money = Some(number(option, value()?, -1_000_000, 1_000_000)?);
                }
                "--tier" => {
                    let tier = Quality::from_name(value()?);
                    options.tier = Some(tier.ok_or("--tier needs low, medium or high")?);
                }
                "--platform" => {
                    let platform = Platform::from_name(value()?);
                    options.platform = Some(
                        platform
                            .ok_or("--platform needs phone, built-in-chip, browser or computer")?,
                    );
                }
                "--sharpness" => {
                    let sharpness = Sharpness::from_text(value()?);
                    options.sharpness =
                        Some(sharpness.ok_or("--sharpness needs 100, 85, 75, 67 or 50")?);
                }
                "--picture" => picture = Some(PathBuf::from(value()?)),
                "--after" => after = Some(number(option, value()?, 0.0, 600.0)?),
                _ => return Err(format!("There is no option {option}.\n\n{OPTIONS}")),
            }
        }
        options.picture = picture.map(|path| Picture::new(path, after));
        if after.is_some() && options.picture.is_none() {
            return Err("--after says when to take a picture, so it needs --picture".into());
        }
        Ok(options)
    }

    /// Changes what the unit chose.
    pub(super) fn change(&self, scene: &mut Scene) {
        scene.hour = self.hour.unwrap_or(scene.hour);
        scene.nights = self.nights.unwrap_or(scene.nights);
        scene.weather = self.weather.or(scene.weather);
        scene.speed = self.speed.or(scene.speed);
        scene.broken = self.broken.unwrap_or(scene.broken);
        scene.kit = match (self.kit, self.bike) {
            (Some(kit), Some(kind)) => kit.on(kind),
            // A unit for another bike keeps it, whatever is on it.
            (Some(kit), None) if scene.kit.rides() != BikeKind::Taxi => kit.on(scene.kit.rides()),
            (Some(kit), None) => kit,
            (None, kind) => scene.kit.on(kind.unwrap_or(scene.kit.rides())),
        };
        scene.money = self.money.unwrap_or(scene.money);
        scene.busy |= self.busy;
        if let Some(start) = self.at.as_deref().and_then(|name| place::start(name, scene.region)) {
            scene.start = start;
        }
    }
}

fn number<T: FromStr + PartialOrd + std::fmt::Display>(
    option: &str,
    text: &str,
    low: T,
    high: T,
) -> Result<T, String> {
    let read = text.parse().ok().filter(|it| (&low..=&high).contains(&it));
    read.ok_or_else(|| format!("{option} needs a number from {low} to {high}, not {text}"))
}

fn weather(name: &str) -> Result<Weather, String> {
    match name {
        "dry" => Ok(Weather::Dry),
        "sun" => Ok(Weather::StrongSun),
        "rain" => Ok(Weather::Rain),
        _ => Err(format!("--weather needs dry, sun or rain, not {name}")),
    }
}

fn place_name(name: &str) -> Result<String, String> {
    let names: Vec<_> = place::UNITS.iter().map(|unit| unit.name).collect();
    if place::start(name, Region::default()).is_some() {
        return Ok(name.into());
    }
    Err(format!("--at needs four numbers or one of {}, not {name}", names.join(", ")))
}

fn map(name: &str) -> Result<Region, String> {
    let names = || Region::ALL.map(Region::key).join(", ");
    Region::from_key(name).ok_or_else(|| format!("--map needs one of {}, not {name}", names()))
}

/// The name of a part on the command line.
pub(super) fn spoken(part: Part) -> String {
    part_name(part).replace('_', "-")
}

fn broken(names: &str) -> Result<Broken, String> {
    names.split(',').try_fold(Broken::default(), |broken, name| {
        let part = Part::ALL.into_iter().find(|part| spoken(*part) == name);
        part.map(|part| broken.with(part)).ok_or_else(|| {
            let names = Part::ALL.map(spoken).join(", ");
            format!("--broken needs some of {names}, with a comma between them, not {name}")
        })
    })
}

fn kit(names: &str) -> Result<Kit, String> {
    names.split(',').try_fold(Kit::default(), |kit, name| {
        let item = Item::ALL.into_iter().find(|item| item_name(*item) == name);
        item.map(|item| kit.with(item)).ok_or_else(|| {
            let names = Item::ALL.map(item_name).join(", ");
            format!("--kit needs some of {names}, with a comma between them, not {name}")
        })
    })
}
