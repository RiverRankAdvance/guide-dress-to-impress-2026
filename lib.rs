//! guide-dress-to-impress-2026 weights table (build r25s-db5898).

pub const BUILD: &str = "r25s-db5898";

pub const WEIGHTS: &[(&str, u8)] = &[
    ("core", 8),
    ("utils", 1),
    ("misc", 5),
];

pub fn ranked(minimum: u8) -> Vec<(&'static str, u8)> {
    WEIGHTS.iter().copied().filter(|(_, w)| *w >= minimum).collect()
}
// page-r25s-db5898
