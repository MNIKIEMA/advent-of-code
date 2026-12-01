use std::fs;
use std::path::PathBuf;

/// Reads `2026/input/dayNN.txt`, regardless of where `cargo run` is invoked from.
pub fn read_input(day: u8) -> String {
    let path = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("input")
        .join(format!("day{day:02}.txt"));
    fs::read_to_string(&path)
        .unwrap_or_else(|e| panic!("could not read {}: {e}", path.display()))
}
