//! A link that carries a choice of the generator, as `theme-share.ts` writes
//! and reads it.

use super::generator::{GeneratorChoice, RADII};
use super::neutrals::NeutralFamily;

pub const THEMES_PATH: &str = "/themes";

pub const GENERATOR_ANCHOR: &str = "generator";

pub const MAX_HUE: u16 = 359;

fn param_of<'a>(search: &'a str, name: &str) -> Option<&'a str> {
    let query = search.trim_start_matches('?');
    let mut params = query.split('&');
    params.find_map(|param| {
        let (key, value) = param.split_once('=')?;
        (key == name).then_some(value)
    })
}

/// The choice of a link's query. A link only carries one when its three
/// parts are valid. Anything else is ignored.
pub fn choice_from_search(search: &str) -> Option<GeneratorChoice> {
    let hue: u16 = param_of(search, "hue")?.parse().ok()?;
    if hue > MAX_HUE {
        return None;
    }
    let neutral = NeutralFamily::from_id(param_of(search, "neutral")?)?;
    let radius_text = param_of(search, "radius")?;
    let radius = RADII.into_iter().find(|radius| *radius == radius_text)?;
    Some(GeneratorChoice {
        hue,
        neutral,
        radius,
    })
}

pub fn share_url_of(origin: &str, choice: GeneratorChoice) -> String {
    let GeneratorChoice {
        hue,
        neutral,
        radius,
    } = choice;
    let neutral = neutral.id();
    format!("{origin}{THEMES_PATH}?hue={hue}&neutral={neutral}&radius={radius}#{GENERATOR_ANCHOR}")
}
