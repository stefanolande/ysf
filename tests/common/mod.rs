//! Loads golden fixtures: lines of "<input hex> <output hex>", '#' starts a comment.
#![allow(dead_code)]

fn unhex(s: &str) -> Vec<u8> {
    (0..s.len())
        .step_by(2)
        .map(|i| u8::from_str_radix(&s[i..i + 2], 16).unwrap())
        .collect()
}

pub fn cases(name: &str) -> Vec<(Vec<u8>, Vec<u8>)> {
    let path = format!("{}/tests/fixtures/{name}.txt", env!("CARGO_MANIFEST_DIR"));
    let text = std::fs::read_to_string(&path).unwrap_or_else(|e| panic!("{path}: {e}"));
    text.lines()
        .filter(|l| !l.starts_with('#') && !l.trim().is_empty())
        .map(|l| {
            let (i, o) = l.split_once(' ').expect("fixture line");
            (unhex(i), unhex(o))
        })
        .collect()
}
