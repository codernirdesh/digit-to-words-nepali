//! Runs every case in `shared/fixtures/*.json` against the Rust crate.
//!
//! The fixtures live outside this package, so this test is not shipped in the
//! published crate (see `include` in Cargo.toml).

mod support;

use std::fs;
use std::path::Path;

use serde_json::Value;

#[test]
fn shared_fixtures() {
    let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../shared/fixtures");
    let mut files: Vec<_> = fs::read_dir(&dir)
        .unwrap_or_else(|e| panic!("cannot read {}: {e}", dir.display()))
        .map(|entry| entry.unwrap().path())
        .filter(|p| p.extension().is_some_and(|e| e == "json"))
        .collect();
    files.sort();
    assert!(!files.is_empty(), "no fixtures found in {}", dir.display());

    let (mut total, mut failures) = (0, Vec::new());
    for file in &files {
        let json: Value = serde_json::from_str(&fs::read_to_string(file).unwrap()).unwrap();
        for case in json["cases"].as_array().expect("cases array") {
            total += 1;
            let actual = support::cases::evaluate(case);
            let expected = &case["expected"];
            // A words case may list only one of ne/en.
            let matches = match (expected, &actual) {
                (Value::Object(exp), Value::Object(act)) if !exp.contains_key("error") => {
                    exp.iter().all(|(k, v)| act.get(k) == Some(v))
                }
                _ => expected == &actual,
            };
            if !matches {
                failures.push(format!(
                    "{} :: {}\n    expected {expected}\n    actual   {actual}",
                    file.file_name().unwrap().to_string_lossy(),
                    case["name"].as_str().unwrap_or("?"),
                ));
            }
        }
    }
    assert!(
        failures.is_empty(),
        "{} of {total} fixture cases failed:\n{}",
        failures.len(),
        failures.join("\n")
    );
    println!("{total} fixture cases passed");
}
