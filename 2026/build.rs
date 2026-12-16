use std::env;
use std::fs;
use std::path::PathBuf;

/// Scans `src/` for `dayNN.rs` files and generates `$OUT_DIR/days.rs` containing
/// the module declarations and a `DAYS` table mapping day number to `run`.
fn main() {
    let src_dir = PathBuf::from(env::var("CARGO_MANIFEST_DIR").unwrap()).join("src");
    println!("cargo:rerun-if-changed=src");

    let mut days: Vec<(u32, PathBuf)> = fs::read_dir(&src_dir)
        .expect("Failed to read src directory")
        .filter_map(|entry| {
            let path = entry.ok()?.path();
            let stem = path.file_name()?.to_str()?.strip_suffix(".rs")?;
            let digits = stem.strip_prefix("day")?;
            if digits.len() != 2 || !digits.chars().all(|c| c.is_ascii_digit()) {
                return None;
            }
            Some((digits.parse().ok()?, path))
        })
        .collect();
    days.sort();

    let mut out = String::new();
    for (day, path) in &days {
        out += &format!(
            "#[path = {:?}]\nmod day{:02};\n",
            path.to_str().unwrap(),
            day
        );
    }
    out += "\ntype DayFn = fn(&str);\n\npub const DAYS: &[(i32, DayFn)] = &[\n";
    for (day, _) in &days {
        out += &format!("    ({day}, day{day:02}::run),\n");
    }
    out += "];\n";

    let out_path = PathBuf::from(env::var("OUT_DIR").unwrap()).join("days.rs");
    fs::write(out_path, out).expect("Failed to write generated days.rs");
}
