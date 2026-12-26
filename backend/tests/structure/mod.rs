//! The rules for files and folders. What they are for is in `backend/CLAUDE.md`.

use std::{
    fs,
    path::{Path, PathBuf},
};

fn files(folder: &str) -> Vec<PathBuf> {
    fn walk(folder: &Path, found: &mut Vec<PathBuf>) {
        for entry in fs::read_dir(folder).unwrap() {
            let path = entry.unwrap().path();
            if path.is_dir() {
                walk(&path, found);
            } else if path.extension().is_some_and(|kind| kind == "rs") {
                found.push(path);
            }
        }
    }
    let mut found = Vec::new();
    walk(&Path::new(env!("CARGO_MANIFEST_DIR")).join(folder), &mut found);
    assert!(!found.is_empty());
    found
}

#[test]
fn a_long_file_is_split_by_use_case() {
    let too_long = |folder, most| {
        files(folder).into_iter().filter(move |file| {
            let most = if file.ends_with("tests.rs") { 600 } else { most };
            fs::read_to_string(file).unwrap().lines().count() > most
        })
    };
    let found: Vec<PathBuf> = too_long("src", 400).chain(too_long("tests", 600)).collect();
    assert!(found.is_empty(), "{found:#?}");
}

#[test]
fn a_folder_has_the_name_of_what_it_does() {
    const VAGUE: [&str; 8] = ["utils", "util", "helpers", "common", "shared", "misc", "services", "models"];
    let found: Vec<PathBuf> = files("src")
        .into_iter()
        .chain(files("tests"))
        .filter(|file| {
            let name = |part: Option<&std::ffi::OsStr>| VAGUE.contains(&part.unwrap_or_default().to_str().unwrap());
            name(file.file_stem()) || name(file.parent().unwrap().file_name())
        })
        .collect();
    assert!(found.is_empty(), "{found:#?}");
}

#[test]
fn the_platform_knows_no_feature() {
    let found: Vec<PathBuf> = files("src/platform")
        .into_iter()
        .filter(|file| {
            let text = fs::read_to_string(file).unwrap();
            text.lines().any(|line| line.contains("features::") && !line.trim_start().starts_with("//"))
        })
        .collect();
    assert!(found.is_empty(), "{found:#?}");
}
