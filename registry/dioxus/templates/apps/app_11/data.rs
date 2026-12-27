use super::model::{Batch, Image};
use super::picture::{Ratio, Recipe, Style};

pub const STUDIO_NAME: &str = "Paperlight";

pub const STARTING_CREDITS: u32 = 36;

pub static IDEAS: [&str; 6] = [
    "Paper boats crossing a flooded market at dawn",
    "Three moons over a quiet observatory",
    "A quilt made of tram tickets",
    "Rooftops after the first snow",
    "Seeds drifting between two greenhouses",
    "A lighthouse drawn from memory",
];

fn batch(id: u32, prompt: &str, recipe: Recipe, seeds: [u32; 4], saved: &[u32]) -> Batch {
    let images = seeds.into_iter().zip(1..).map(|(seed, place)| Image {
        id: id * 10 + place,
        seed,
        is_saved: saved.contains(&place),
    });
    Batch {
        id,
        prompt: prompt.to_string(),
        recipe,
        images: images.collect(),
        progress: 100,
        parent: None,
    }
}

pub fn starting_batches() -> Vec<Batch> {
    let orbit = Recipe {
        style: Style::Orbit,
        ratio: Ratio::Square,
        palette: 2,
        detail: 5,
    };
    let cutout = Recipe {
        style: Style::Cutout,
        ratio: Ratio::Wide,
        palette: 0,
        detail: 6,
    };
    let weave = Recipe {
        style: Style::Weave,
        ratio: Ratio::Square,
        palette: 3,
        detail: 5,
    };
    vec![
        batch(
            3,
            "Three moons over a quiet observatory",
            orbit,
            [31, 58, 77, 104],
            &[2],
        ),
        batch(
            2,
            "Paper boats crossing a flooded market at dawn",
            cutout,
            [12, 45, 63, 91],
            &[1, 4],
        ),
        batch(
            1,
            "A quilt made of tram tickets",
            weave,
            [7, 22, 39, 86],
            &[],
        ),
    ]
}
