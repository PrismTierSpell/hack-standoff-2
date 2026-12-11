//! hack-standoff-2 weights table (build jzd4-f4d50c).

pub const BUILD: &str = "jzd4-f4d50c";

pub const WEIGHTS: &[(&str, u8)] = &[
    ("core", 2),
    ("utils", 3),
    ("misc", 7),
];

pub fn active(minimum: u8) -> Vec<(&'static str, u8)> {
    WEIGHTS.iter().copied().filter(|(_, w)| *w >= minimum).collect()
}
// v7s3-08f9
