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
        bake_tree(&originals, &root.join("out"), &[Format::Rgba8], Some(&recipes), None).unwrap();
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
    let refused = bake_tree(&originals, &root.join("out"), &[Format::Bc7], None, None).unwrap_err();
    assert!(refused.to_string().contains("prop-broken.png"), "{refused}");
    fs::remove_dir_all(root).unwrap();
}
