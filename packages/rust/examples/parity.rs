//! Differential-testing helper for `scripts/verify-parity.mjs`; not part of
//! the published crate.
//!
//! Reads a JSON array of fixture-style cases from the file named on the
//! command line and prints a JSON array with the Rust result for each.

#[path = "../tests/support/cases.rs"]
mod cases;

fn main() {
    let path = std::env::args().nth(1).expect("usage: parity <cases.json>");
    let text = std::fs::read_to_string(&path).expect("cannot read cases file");
    let input: serde_json::Value = serde_json::from_str(&text).expect("cases file must be JSON");
    let results: Vec<_> = input
        .as_array()
        .expect("expected a JSON array")
        .iter()
        .map(cases::evaluate)
        .collect();
    println!("{}", serde_json::Value::Array(results));
}
