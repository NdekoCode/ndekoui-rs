use crate::components::ui::avatar_art::{ArtShape, FaceFeature};

use super::model::Tab;

pub const TABS: [Tab; 9] = [
    Tab::Style,
    Tab::Colors,
    Tab::Shape,
    Tab::Feature(FaceFeature::Skin),
    Tab::Feature(FaceFeature::Hair),
    Tab::Feature(FaceFeature::HairColor),
    Tab::Feature(FaceFeature::Eyes),
    Tab::Feature(FaceFeature::Mouth),
    Tab::Feature(FaceFeature::Extra),
];

pub const SHAPES: [(ArtShape, &str); 3] = [
    (ArtShape::Circle, "Circle"),
    (ArtShape::Rounded, "Rounded"),
    (ArtShape::Square, "Square"),
];

pub const SEEDS: [&str; 12] = [
    "Juniper Vale",
    "Bram Holloway",
    "Tilda Moreau",
    "Caspian Wold",
    "Odette Farr",
    "Rune Alder",
    "Mabel Quist",
    "Ezra Lund",
    "Ophelia Dray",
    "Silas Brook",
    "Nell Harrow",
    "Tobin Marsh",
];

pub const SIZES: [(&str, u32); 3] = [("128", 128), ("256", 256), ("512", 512)];
