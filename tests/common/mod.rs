use std::fs;
use std::path::PathBuf;

/// Loads a file from the `input/` folder, e.g. `load("2026/day01_input.txt")` or `load("2026/day01_example_1.txt")`.
pub fn load(file: &str) -> String {
    let path = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("input")
        .join(file);
    fs::read_to_string(&path).unwrap_or_else(|e| panic!("could not read {}: {e}", path.display()))
}
