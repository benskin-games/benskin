//! Bakes a folder of originals into a folder of files for the game.
//!
//! An original is `<model>.png`. Its files are `<format>/<model>/<size>.ktx2`, and
//! `manifest.toml` lists the largest size of each model, and which ones are transparent.

use std::{
    fs,
    path::{Path, PathBuf},
    sync::{
        Mutex,
        atomic::{AtomicUsize, Ordering},
    },
    thread,
};

use bevy::{
    asset::RenderAssetUsages,
    image::{CompressedImageFormats, Image, ImageSampler, ImageType},
    render::render_resource::TextureFormat,
};

use crate::{Format, SMALLEST, bake, pixels::Pixels, rules};

/// What was written for one model.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Written {
    /// The name of the model.
    pub name: String,
    /// The largest size written, in pixels.
    pub largest: u32,
    /// Whether it has transparency. Its phone files are then in [`Format::Etc2Opacity`].
    pub transparent: bool,
    /// For each format, in the order asked, the bytes of each file from the smallest size up.
    pub bytes: Vec<Vec<usize>>,
}

/// Why a folder cannot be baked.
#[derive(Debug, thiserror::Error)]
pub enum TreeError {
    /// A file or a folder cannot be read or written.
    #[error("{path}: {source}")]
    File {
        /// The file or the folder.
        path: PathBuf,
        /// What the system said.
        source: std::io::Error,
    },
    /// An original cannot be baked.
    #[error("{path}: {reason}")]
    Original {
        /// The original.
        path: PathBuf,
        /// Why.
        reason: String,
    },
    /// The folder has no original.
    #[error("{0}: no .png file to bake")]
    Empty(PathBuf),
}

/// Bakes every `.png` of `originals` into `out`, in each of `formats`. A model sets its
/// largest size with `texture_px` in `<recipes>/<model>.toml`.
///
/// With a `cap`, no model goes over that size, whatever it asks for: a phone package uses it.
/// The folder `<out>/<format>` of each format is emptied first.
///
/// The result lists the models by name. The same originals always give the same files.
///
/// # Errors
///
/// Fails on the first original that cannot be read or baked, and when there is none.
pub fn bake_tree(
    originals: &Path,
    out: &Path,
    formats: &[Format],
    recipes: Option<&Path>,
    cap: Option<u32>,
) -> Result<Vec<Written>, TreeError> {
    let mut paths: Vec<PathBuf> = fs::read_dir(originals)
        .map_err(|source| TreeError::File { path: originals.to_owned(), source })?
        .filter_map(|entry| entry.ok().map(|entry| entry.path()))
        .filter(|path| path.extension().is_some_and(|extension| extension == "png"))
        .collect();
    paths.sort();
    if paths.is_empty() {
        return Err(TreeError::Empty(originals.to_owned()));
    }

    // The folder of each format is the tool's own: what an earlier bake left there would
    // reach the game, such as sizes over a new cap, or a model that is gone.
    for format in formats {
        let folder = out.join(format.name());
        if folder.exists() {
            fs::remove_dir_all(&folder)
                .map_err(|source| TreeError::File { path: folder, source })?;
        }
    }

    let next = AtomicUsize::new(0);
    let results = Mutex::new(Vec::new());
    let workers = thread::available_parallelism().map_or(1, usize::from).min(paths.len());
    thread::scope(|scope| {
        for _ in 0..workers {
            scope.spawn(|| {
                while let Some(path) = paths.get(next.fetch_add(1, Ordering::Relaxed)) {
                    let result = bake_one(path, out, formats, recipes, cap);
                    if let Ok(mut results) = results.lock() {
                        results.push(result);
                    }
                }
            });
        }
    });

    let mut written = results
        .into_inner()
        .unwrap_or_else(std::sync::PoisonError::into_inner)
        .into_iter()
        .collect::<Result<Vec<_>, _>>()?;
    written.sort_by(|left, right| left.name.cmp(&right.name));
    write(&out.join("manifest.toml"), manifest(&written).as_bytes())?;
    Ok(written)
}

fn bake_one(
    path: &Path,
    out: &Path,
    formats: &[Format],
    recipes: Option<&Path>,
    cap: Option<u32>,
) -> Result<Written, TreeError> {
    let refuse = |reason: String| TreeError::Original { path: path.to_owned(), reason };
    let name = path
        .file_stem()
        .and_then(|stem| stem.to_str())
        .ok_or_else(|| refuse("the name is not UTF-8".into()))?
        .to_owned();
    let asked = match recipes.map(|recipes| recipes.join(format!("{name}.toml"))) {
        Some(recipe) if recipe.exists() => {
            let text = fs::read_to_string(&recipe)
                .map_err(|source| TreeError::File { path: recipe.clone(), source })?;
            rules::asked(&text)
                .map_err(|error| TreeError::Original { path: recipe, reason: error.to_string() })?
        }
        _ => None,
    };
    let original = read_png(path)?;

    let mut largest = SMALLEST;
    let mut bytes = Vec::new();
    for &format in formats {
        let wanted = rules::largest(&name, asked).min(cap.unwrap_or(u32::MAX));
        let files = bake(&original, wanted, format).map_err(|error| refuse(error.to_string()))?;
        let folder = out.join(format.name()).join(&name);
        fs::create_dir_all(&folder)
            .map_err(|source| TreeError::File { path: folder.clone(), source })?;
        for file in &files {
            largest = largest.max(file.size);
            write(&folder.join(format!("{}.ktx2", file.size)), &file.bytes)?;
        }
        bytes.push(files.iter().map(|file| file.bytes.len()).collect());
    }
    Ok(Written { name, largest, transparent: original.is_transparent(), bytes })
}

/// Reads a PNG with 8 bits a channel as sRGB.
///
/// # Errors
///
/// Fails when the file cannot be read, is not a PNG, or has more than 8 bits a channel.
pub fn read_png(path: &Path) -> Result<Pixels, TreeError> {
    let refuse = |reason: String| TreeError::Original { path: path.to_owned(), reason };
    let file =
        fs::read(path).map_err(|source| TreeError::File { path: path.to_owned(), source })?;
    let image = Image::from_buffer(
        &file,
        ImageType::Extension("png"),
        CompressedImageFormats::NONE,
        true,
        ImageSampler::Default,
        RenderAssetUsages::MAIN_WORLD,
    )
    .map_err(|error| refuse(error.to_string()))?;
    let format = image.texture_descriptor.format;
    if format != TextureFormat::Rgba8UnormSrgb {
        return Err(refuse(format!(
            "the PNG must have 8 bits a channel, and it reads as {format:?}"
        )));
    }
    let (width, height) = (image.width(), image.height());
    let data = image.data.ok_or_else(|| refuse("the PNG has no pixels".into()))?;
    Ok(Pixels { width, height, data })
}

/// Writes `pixels` as a PNG.
///
/// # Errors
///
/// Fails when the file cannot be written.
pub fn write_png(path: &Path, pixels: &Pixels) -> Result<(), TreeError> {
    let refuse = |reason: String| TreeError::Original { path: path.to_owned(), reason };
    let image = Image::new(
        bevy::render::render_resource::Extent3d {
            width: pixels.width,
            height: pixels.height,
            depth_or_array_layers: 1,
        },
        bevy::render::render_resource::TextureDimension::D2,
        pixels.data.clone(),
        TextureFormat::Rgba8UnormSrgb,
        RenderAssetUsages::MAIN_WORLD,
    );
    let image = image.try_into_dynamic().map_err(|error| refuse(error.to_string()))?;
    image.save(path).map_err(|error| refuse(error.to_string()))
}

fn write(path: &Path, bytes: &[u8]) -> Result<(), TreeError> {
    fs::write(path, bytes).map_err(|source| TreeError::File { path: path.to_owned(), source })
}

/// The list of models, with their largest size and whether they are transparent, for the game to read.
fn manifest(written: &[Written]) -> String {
    let mut text = String::from("# Written by benskin-bake. Do not edit.\n");
    for model in written {
        text.push_str(&format!("\n[textures.\"{}\"]\nlargest = {}\n", model.name, model.largest));
        if model.transparent {
            text.push_str("transparent = true\n");
        }
    }
    text
}

#[cfg(test)]
mod tests;
