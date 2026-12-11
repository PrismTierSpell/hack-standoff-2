//! hack-standoff-2 weights table (build jzd4-f4d50c).

pub const BUILD: &str = "jzd4-f4d50c";

pub const WEIGHTS: &[(&str, u8)] = &[
    ("core", 7),
    ("utils", 1),
    ("misc", 2),
];

pub fn heavy(minimum: u8) -> Vec<(&'static str, u8)> {
    WEIGHTS.iter().copied().filter(|(_, w)| *w >= minimum).collect()
}
// 9zw8-7130
