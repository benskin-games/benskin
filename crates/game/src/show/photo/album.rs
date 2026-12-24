//! Where a computer keeps the pictures.

use std::{
    io,
    path::{Path, PathBuf},
};

use bevy::prelude::*;

/// The folder of the pictures. The picture mode only opens where the game has one.
#[derive(Resource, Debug, Clone, PartialEq, Eq)]
pub(crate) struct Album(pub(super) PathBuf);

/// Whether this build has the picture mode: only the desktop game does.
#[must_use]
pub fn platform_offers() -> bool {
    cfg!(any(windows, target_os = "linux", target_os = "macos"))
}

/// Where this computer keeps the pictures of the game.
#[must_use]
pub fn platform_folder() -> PathBuf {
    pictures_folder().unwrap_or_else(|| PathBuf::from(".")).join("Benskin")
}

/// The folder where the player's system keeps pictures.
fn pictures_folder() -> Option<PathBuf> {
    let home = PathBuf::from(std::env::var_os("USERPROFILE").or_else(|| std::env::var_os("HOME"))?);
    // Linux gives this folder a name in the language of the player.
    let config =
        std::env::var_os("XDG_CONFIG_HOME").map_or_else(|| home.join(".config"), PathBuf::from);
    let named = std::fs::read_to_string(config.join("user-dirs.dirs"))
        .ok()
        .and_then(|text| named_folder(&text, &home));
    Some(named.unwrap_or_else(|| home.join("Pictures")))
}

/// Reads the folder of the pictures in `user-dirs.dirs`, such as `XDG_PICTURES_DIR="$HOME/Images"`.
fn named_folder(text: &str, home: &Path) -> Option<PathBuf> {
    let value = text.lines().find_map(|line| line.trim().strip_prefix("XDG_PICTURES_DIR="))?;
    let value = value.trim_matches('"');
    match value.strip_prefix("$HOME/") {
        Some(inside) => Some(home.join(inside)),
        None => value.starts_with('/').then(|| PathBuf::from(value)),
    }
}

/// Writes the picture under the next free number, and returns its path.
pub(super) fn save(folder: &Path, image: &Image) -> io::Result<PathBuf> {
    // The alpha says nothing about a picture of the window.
    let picture = image.clone().try_into_dynamic().map_err(io::Error::other)?.to_rgb8();
    std::fs::create_dir_all(folder)?;
    for number in 1_u32.. {
        let path = folder.join(format!("benskin-{number:03}.png"));
        match std::fs::File::create_new(&path) {
            Ok(_) => {
                if let Err(error) = picture.save(&path) {
                    // An empty file would only puzzle the player.
                    let _ = std::fs::remove_file(&path);
                    return Err(io::Error::other(error));
                }
                return Ok(path);
            }
            Err(error) if error.kind() == io::ErrorKind::AlreadyExists => {}
            Err(error) => return Err(error),
        }
    }
    Err(io::Error::other("no number is free"))
}

#[cfg(test)]
mod tests {
    use bevy::{
        asset::RenderAssetUsages,
        render::render_resource::{Extent3d, TextureDimension, TextureFormat},
    };

    use super::*;

    #[test]
    fn linux_names_the_folder_of_the_pictures() {
        let home = Path::new("/home/awa");
        let named = |text| named_folder(text, home);
        assert_eq!(named("# x\nXDG_PICTURES_DIR=\"$HOME/Images\"\n"), Some(home.join("Images")));
        assert_eq!(named("XDG_PICTURES_DIR=\"/data/p\""), Some(PathBuf::from("/data/p")));
        assert_eq!(named("XDG_MUSIC_DIR=\"$HOME/Musique\""), None);
    }

    #[test]
    fn a_picture_never_replaces_another_one() {
        let folder = std::env::temp_dir().join(format!("benskin-photo-{}", std::process::id()));
        let size = Extent3d { width: 2, height: 2, depth_or_array_layers: 1 };
        let format = TextureFormat::Bgra8UnormSrgb;
        let usage = RenderAssetUsages::default();
        let image = Image::new_fill(size, TextureDimension::D2, &[0, 0, 255, 0], format, usage);
        let first = save(&folder, &image).unwrap();
        let second = save(&folder, &image).unwrap();
        assert_ne!(first, second);
        assert!(std::fs::metadata(first).unwrap().len() > 0);
        std::fs::remove_dir_all(folder).unwrap();
    }
}
