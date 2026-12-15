//! Keeps the table format of `docs/benchmarks.md`.
use std::fs;

const FUNCTIONS: [&str; 4] = [
    "influence_reaction_a",
    "influence_reaction_b",
    "influence_shear",
    "influence_moment",
];

#[test]
fn table_has_three_sizes_for_each_function() {
    let text = fs::read_to_string(concat!(env!("CARGO_MANIFEST_DIR"), "/docs/benchmarks.md"))
        .expect("document is present");
    assert!(text.contains("| function | elements | loop | scalar kernel | simd kernel |"));
    assert!(text.contains("cargo bench --features simd --bench batch"));
    for name in FUNCTIONS {
        for size in ["64", "1000", "100000"] {
            let row = text
                .lines()
                .find(|l| {
                    let cells: Vec<&str> = l.split('|').map(str::trim).collect();
                    cells.get(1) == Some(&name) && cells.get(2) == Some(&size)
                })
                .expect("row is present");
            let cells: Vec<&str> = row.split('|').map(str::trim).collect();
            assert_eq!(cells.len(), 7, "{row}");
            for cell in cells.iter().skip(3).take(3) {
                assert!(cell.parse::<f64>().is_ok_and(|v| v > 0.0), "{row}");
            }
        }
    }
}

#[test]
fn readme_shows_the_feature() {
    let text = fs::read_to_string(concat!(env!("CARGO_MANIFEST_DIR"), "/README.md"))
        .expect("readme is present");
    assert!(text.contains("features = [\"simd\"]"));
    assert!(text.contains("same bits"));
    assert!(text.contains("docs/benchmarks.md"));
}
