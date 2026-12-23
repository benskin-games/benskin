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
mod tests {
    use super::*;
    use crate::sample;

    /// A fresh folder for one test, with two originals and one recipe.
    fn folders(test: &str) -> (PathBuf, PathBuf, PathBuf) {
        let root = std::env::temp_dir().join(format!("benskin-bake-{test}-{}", std::process::id()));
        let _ = fs::remove_dir_all(&root);
        let (originals, recipes) = (root.join("originals"), root.join("recipes"));
        fs::create_dir_all(&originals).unwrap();
        fs::create_dir_all(&recipes).unwrap();
        write_png(&originals.join("prop-bench.png"), &sample::texture(1, 256)).unwrap();
        write_png(&originals.join("sign-bar.png"), &sample::texture(2, 256)).unwrap();
        fs::write(recipes.join("prop-bench.toml"), "texture_px = 128\n").unwrap();
        (root.clone(), originals, recipes)
    }

    fn files(folder: &Path) -> Vec<(PathBuf, Vec<u8>)> {
        let mut found = Vec::new();
        let mut waiting = vec![folder.to_owned()];
        while let Some(next) = waiting.pop() {
            for entry in fs::read_dir(next).unwrap() {
                let path = entry.unwrap().path();
                if path.is_dir() {
                    waiting.push(path);
                } else {
                    found.push((
                        path.strip_prefix(folder).unwrap().to_owned(),
                        fs::read(&path).unwrap(),
                    ));
                }
            }
        }
        found.sort();
        found
    }

    #[test]
    fn png_comes_back_as_it_was_written() {
        let (root, originals, _) = folders("png");
        assert_eq!(read_png(&originals.join("prop-bench.png")).unwrap(), sample::texture(1, 256));
        fs::remove_dir_all(root).unwrap();
    }

    #[test]
    fn each_model_gets_a_folder_in_each_format() {
        let (root, originals, _) = folders("folders");
        bake_tree(&originals, &root.join("out"), &[Format::Bc7, Format::Etc2], None, None).unwrap();
        assert!(root.join("out/etc2/sign-bar/256.ktx2").is_file());
        fs::remove_dir_all(root).unwrap();
    }

    #[test]
    fn recipe_sets_the_largest_size_of_its_model() {
        let (root, originals, recipes) = folders("recipe");
        let written =
            bake_tree(&originals, &root.join("out"), &[Format::Rgba8], Some(&recipes), None)
                .unwrap();
        assert_eq!(
            written.iter().map(|model| (model.name.as_str(), model.largest)).collect::<Vec<_>>(),
            [("prop-bench", 128), ("sign-bar", 256)]
        );
        fs::remove_dir_all(root).unwrap();
    }

    #[test]
    fn cap_stops_every_model_whatever_it_asks_for() {
        let (root, originals, recipes) = folders("cap");
        fs::write(recipes.join("sign-bar.toml"), "texture_px = 256\n").unwrap();
        let written =
            bake_tree(&originals, &root.join("out"), &[Format::Etc2], Some(&recipes), Some(64))
                .unwrap();
        assert_eq!(
            written.iter().map(|model| (model.name.as_str(), model.largest)).collect::<Vec<_>>(),
            [("prop-bench", 64), ("sign-bar", 64)]
        );
        fs::remove_dir_all(root).unwrap();
    }

    #[test]
    fn cap_leaves_no_file_over_it() {
        let (root, originals, _) = folders("cap-files");
        bake_tree(&originals, &root.join("out"), &[Format::Etc2], None, Some(128)).unwrap();
        let names: Vec<PathBuf> =
            files(&root.join("out/etc2/sign-bar")).into_iter().map(|file| file.0).collect();
        assert_eq!(names, [PathBuf::from("128.ktx2"), PathBuf::from("64.ktx2")]);
        fs::remove_dir_all(root).unwrap();
    }

    #[test]
    fn cap_over_what_a_model_asks_for_changes_nothing() {
        let (root, originals, recipes) = folders("cap-high");
        let written =
            bake_tree(&originals, &root.join("out"), &[Format::Rgba8], Some(&recipes), Some(2048))
                .unwrap();
        assert_eq!(written[0].largest, 128);
        fs::remove_dir_all(root).unwrap();
    }

    #[test]
    fn second_bake_with_a_cap_leaves_no_larger_file_of_the_first() {
        let (root, originals, _) = folders("again");
        bake_tree(&originals, &root.join("out"), &[Format::Etc2], None, None).unwrap();
        bake_tree(&originals, &root.join("out"), &[Format::Etc2], None, Some(64)).unwrap();
        let names: Vec<PathBuf> =
            files(&root.join("out/etc2/sign-bar")).into_iter().map(|file| file.0).collect();
        assert_eq!(names, [PathBuf::from("64.ktx2")]);
        fs::remove_dir_all(root).unwrap();
    }

    #[test]
    fn second_bake_leaves_no_model_that_is_gone() {
        let (root, originals, _) = folders("gone");
        bake_tree(&originals, &root.join("out"), &[Format::Etc2], None, None).unwrap();
        fs::remove_file(originals.join("sign-bar.png")).unwrap();
        bake_tree(&originals, &root.join("out"), &[Format::Etc2], None, None).unwrap();
        assert!(!root.join("out/etc2/sign-bar").exists());
        fs::remove_dir_all(root).unwrap();
    }

    #[test]
    fn bake_leaves_the_other_formats_of_the_folder_alone() {
        let (root, originals, _) = folders("others");
        bake_tree(&originals, &root.join("out"), &[Format::Bc7], None, None).unwrap();
        bake_tree(&originals, &root.join("out"), &[Format::Etc2], None, None).unwrap();
        assert!(root.join("out/bc7/sign-bar/64.ktx2").is_file());
        fs::remove_dir_all(root).unwrap();
    }

    #[test]
    fn manifest_lists_the_largest_size_of_each_model() {
        let (root, originals, recipes) = folders("manifest");
        bake_tree(&originals, &root.join("out"), &[Format::Rgba8], Some(&recipes), None).unwrap();
        let manifest: toml::Table =
            fs::read_to_string(root.join("out/manifest.toml")).unwrap().parse().unwrap();
        assert_eq!(manifest["textures"]["prop-bench"]["largest"].as_integer(), Some(128));
        fs::remove_dir_all(root).unwrap();
    }

    #[test]
    fn manifest_says_which_models_are_transparent() {
        let (root, originals, _) = folders("transparent");
        write_png(&originals.join("sign-bar.png"), &sample::cut_out(2, 256)).unwrap();
        bake_tree(&originals, &root.join("out"), &[Format::Etc2], None, None).unwrap();
        let manifest: toml::Table =
            fs::read_to_string(root.join("out/manifest.toml")).unwrap().parse().unwrap();
        let textures = &manifest["textures"];
        assert_eq!(textures["sign-bar"]["transparent"].as_bool(), Some(true));
        assert!(textures["prop-bench"].get("transparent").is_none());
        fs::remove_dir_all(root).unwrap();
    }

    #[test]
    fn same_originals_give_the_same_files() {
        let (root, originals, recipes) = folders("same");
        bake_tree(&originals, &root.join("first"), &Format::ALL, Some(&recipes), None).unwrap();
        bake_tree(&originals, &root.join("second"), &Format::ALL, Some(&recipes), None).unwrap();
        assert_eq!(files(&root.join("first")), files(&root.join("second")));
        fs::remove_dir_all(root).unwrap();
    }

    #[test]
    fn folder_without_an_original_is_refused() {
        let (root, _, recipes) = folders("empty");
        let refused = bake_tree(&recipes, &root.join("out"), &[Format::Bc7], None, None);
        assert!(matches!(refused, Err(TreeError::Empty(_))));
        fs::remove_dir_all(root).unwrap();
    }

    #[test]
    fn original_that_is_not_a_png_is_refused_with_its_path() {
        let (root, originals, _) = folders("broken");
        fs::write(originals.join("prop-broken.png"), b"not a png").unwrap();
        let refused =
            bake_tree(&originals, &root.join("out"), &[Format::Bc7], None, None).unwrap_err();
        assert!(refused.to_string().contains("prop-broken.png"), "{refused}");
        fs::remove_dir_all(root).unwrap();
    }
}
