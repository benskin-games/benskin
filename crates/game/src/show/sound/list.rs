//! The sounds of the game: the file, the group and the level of each one.

use bevy::prelude::*;

/// Every sound of the game. Each one is a file of `assets/sounds`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Sound {
    /// The engine at 2,074 turns a minute.
    EngineLow,
    /// The engine at 8,018 turns a minute.
    EngineMid,
    /// A lively street by day.
    StreetDay,
    /// A crowded market.
    StreetMarket,
    /// Insects, and few people.
    StreetNight,
    /// Heavy rain.
    Rain,
    /// The wind.
    Wind,
    /// Shallow water that rushes over its stones.
    RiverTorrent,
    /// A deep river that hardly moves.
    RiverCalm,
    /// The waves on the beach.
    SeaWaves,
    /// A tune for the bars.
    RadioBikutsi,
    /// Another tune for the bars.
    RadioHighlife,
    /// A makossa tune.
    RadioMakossa,
    /// An afro-trap tune.
    RadioAfrotrap,
    /// A mbolé tune.
    RadioMbole,
    /// A bend-skin tune.
    RadioBendskin,
    /// An assiko tune.
    RadioAssiko,
    /// A coupé-décalé tune.
    RadioCoupedecale,
    /// A quick press on the horn.
    HornShort,
    /// A long press on the horn.
    HornLong,
    /// Tyres that slide on earth.
    Skid,
    /// A wheel in a puddle.
    Splash,
    /// A wheel in a pothole.
    HitLight,
    /// A crash.
    HitHard,
    /// The headlamp breaks.
    BreakLamp,
    /// The mirror breaks.
    BreakMirror,
    /// The mudguard bends.
    BreakMudguard,
    /// The seat tears.
    BreakSeat,
    /// Someone steals from the driver.
    WarningTheft,
    /// An angry man.
    ShoutMan,
    /// An annoyed woman.
    ShoutWoman,
    /// Someone jumps with fright.
    ShoutFright,
    /// Someone calls the driver.
    ShoutHey,
    /// A dog barks.
    DogBark,
    /// A dog growls before it bites.
    DogGrowl,
    /// Metal scrapes along metal.
    CrashScrape,
    /// Sheet metal folds.
    CrashCrunch,
    /// Metal, glass and pieces at once.
    CrashSmash,
    /// Planks break and fall.
    CrashWood,
    /// The bike hits a body.
    CrashThud,
    /// A goat runs away.
    GoatFright,
    /// Hens run away.
    HensFright,
    /// A zebu runs away.
    ZebuFright,
    /// A pig runs away.
    PigFright,
    /// People see a hard crash.
    PeopleGasp,
}

/// What the bars play, one after the other.
pub(super) const TUNES: [Sound; 8] = [
    Sound::RadioBikutsi,
    Sound::RadioAfrotrap,
    Sound::RadioHighlife,
    Sound::RadioMbole,
    Sound::RadioMakossa,
    Sound::RadioBendskin,
    Sound::RadioAssiko,
    Sound::RadioCoupedecale,
];
/// The place of every tune in the mix.
pub(super) const TUNE_LEVEL: f32 = 0.45;

/// Sounds whose volume the player sets together.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Group {
    /// The bike, the hits, the voices and the animals.
    Effects,
    /// The street, the rain, the wind and the water.
    Street,
    /// The music of the bars.
    Radio,
}

impl Sound {
    /// Every sound.
    pub const ALL: [Self; 45] = [
        Self::EngineLow,
        Self::EngineMid,
        Self::StreetDay,
        Self::StreetMarket,
        Self::StreetNight,
        Self::Rain,
        Self::Wind,
        Self::RiverTorrent,
        Self::RiverCalm,
        Self::SeaWaves,
        Self::RadioBikutsi,
        Self::RadioHighlife,
        Self::RadioMakossa,
        Self::RadioAfrotrap,
        Self::RadioMbole,
        Self::RadioBendskin,
        Self::RadioAssiko,
        Self::RadioCoupedecale,
        Self::HornShort,
        Self::HornLong,
        Self::Skid,
        Self::Splash,
        Self::HitLight,
        Self::HitHard,
        Self::BreakLamp,
        Self::BreakMirror,
        Self::BreakMudguard,
        Self::BreakSeat,
        Self::WarningTheft,
        Self::ShoutMan,
        Self::ShoutWoman,
        Self::ShoutFright,
        Self::ShoutHey,
        Self::DogBark,
        Self::DogGrowl,
        Self::CrashScrape,
        Self::CrashCrunch,
        Self::CrashSmash,
        Self::CrashWood,
        Self::CrashThud,
        Self::GoatFright,
        Self::HensFright,
        Self::ZebuFright,
        Self::PigFright,
        Self::PeopleGasp,
    ];

    /// Its file, without the folder and the ending.
    #[must_use]
    pub fn name(self) -> &'static str {
        match self {
            Self::EngineLow => "engine-low",
            Self::EngineMid => "engine-mid",
            Self::StreetDay => "street-day",
            Self::StreetMarket => "street-market",
            Self::StreetNight => "street-night",
            Self::Rain => "rain",
            Self::Wind => "wind",
            Self::RiverTorrent => "river-torrent",
            Self::RiverCalm => "river-calm",
            Self::SeaWaves => "sea-waves",
            Self::RadioBikutsi => "radio-bikutsi",
            Self::RadioHighlife => "radio-highlife",
            Self::RadioMakossa => "radio-makossa",
            Self::RadioAfrotrap => "radio-afrotrap",
            Self::RadioMbole => "radio-mbole",
            Self::RadioBendskin => "radio-bendskin",
            Self::RadioAssiko => "radio-assiko",
            Self::RadioCoupedecale => "radio-coupedecale",
            Self::HornShort => "horn-short",
            Self::HornLong => "horn-long",
            Self::Skid => "skid",
            Self::Splash => "splash",
            Self::HitLight => "hit-light",
            Self::HitHard => "hit-hard",
            Self::BreakLamp => "break-lamp",
            Self::BreakMirror => "break-mirror",
            Self::BreakMudguard => "break-mudguard",
            Self::BreakSeat => "break-seat",
            Self::WarningTheft => "warning-theft",
            Self::ShoutMan => "shout-man",
            Self::ShoutWoman => "shout-woman",
            Self::ShoutFright => "shout-fright",
            Self::ShoutHey => "shout-hey",
            Self::DogBark => "dog-bark",
            Self::DogGrowl => "dog-growl",
            Self::CrashScrape => "crash-scrape",
            Self::CrashCrunch => "crash-crunch",
            Self::CrashSmash => "crash-smash",
            Self::CrashWood => "crash-wood",
            Self::CrashThud => "crash-thud",
            Self::GoatFright => "goat-fright",
            Self::HensFright => "hens-fright",
            Self::ZebuFright => "zebu-fright",
            Self::PigFright => "pig-fright",
            Self::PeopleGasp => "people-gasp",
        }
    }

    /// Whose volume it follows.
    #[must_use]
    pub fn group(self) -> Group {
        match self {
            Self::StreetDay | Self::StreetMarket | Self::StreetNight => Group::Street,
            Self::Rain | Self::Wind => Group::Street,
            Self::RiverTorrent | Self::RiverCalm | Self::SeaWaves => Group::Street,
            _ if TUNES.contains(&self) => Group::Radio,
            _ => Group::Effects,
        }
    }

    /// Its place in the mix, from 0 to 1. The files of the short sounds are much louder than the
    /// loops, so they start lower.
    pub(super) fn level(self) -> f32 {
        match self {
            Self::EngineLow | Self::EngineMid => 1.0,
            Self::StreetDay | Self::StreetMarket | Self::StreetNight => 0.35,
            Self::Rain => 0.6,
            Self::Wind => 0.4,
            Self::RiverTorrent => 1.0,
            Self::RiverCalm => 0.6,
            Self::SeaWaves => 0.8,
            Self::HornShort | Self::HornLong => 0.4,
            Self::Skid | Self::Splash => 0.35,
            Self::HitLight | Self::HitHard => 0.5,
            Self::BreakLamp | Self::BreakMirror | Self::BreakMudguard | Self::BreakSeat => 0.5,
            Self::WarningTheft => 0.45,
            Self::ShoutMan | Self::ShoutWoman | Self::ShoutFright | Self::ShoutHey => 0.45,
            Self::DogBark | Self::DogGrowl => 0.45,
            Self::CrashScrape | Self::CrashCrunch | Self::CrashSmash | Self::CrashWood => 0.75,
            Self::CrashThud => 1.0,
            Self::GoatFright | Self::PigFright => 0.35,
            Self::HensFright | Self::ZebuFright | Self::PeopleGasp => 0.45,
            _ => TUNE_LEVEL,
        }
    }

    pub(super) fn load(self, assets: &AssetServer) -> Handle<AudioSource> {
        assets.load(format!("sounds/{}.ogg", self.name()))
    }
}
