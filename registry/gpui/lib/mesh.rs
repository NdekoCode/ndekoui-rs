#![allow(dead_code, reason = "a project uses only some of them")]

use ndekoui_gpui::mesh as lights;
use ndekoui_gpui::paint::oklch;
use ndekoui_gpui::photos::photo_of;
use ndekoui_gpui::prelude::*;

/// The part that shows a name as a picture, when the app gives one.
const PART: &str = "mesh-tile";

const PERCENT: f32 = 100.0;

const MIDDLE: (f32, f32) = (0.5, 0.5);

/// A ball of colour under three lights, each at a place given in shares of the box.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct MeshStyle {
    pub mesh: Hsla,
    pub key: (f32, f32),
    pub shade: (f32, f32),
    pub rim: (f32, f32),
    /// The picture that hides the lights.
    pub photo: Option<&'static str>,
}

impl MeshStyle {
    /// The whole background. It is made for square boxes.
    pub fn look(self) -> Look {
        let lit = Look::new().mesh_fill_at(self.mesh, self.key, self.shade, self.rim);
        let Some(photo) = self.photo else {
            return lit;
        };
        lit.picture(photo)
    }
}

fn share_of(text: &str) -> f32 {
    let number = text.trim_end_matches('%').parse::<f32>();
    number.unwrap_or_default() / PERCENT
}

/// The core writes a place as `23% 83%`.
fn place_of(css: &str) -> (f32, f32) {
    let Some((left, top)) = css.split_once(' ') else {
        return MIDDLE;
    };
    (share_of(left), share_of(top))
}

/// The core writes a colour as `oklch(0.77 0.125 220)`.
fn color_of(css: &str) -> Hsla {
    let inside = css.trim_start_matches("oklch(").trim_end_matches(')');
    let mut numbers = inside.split(' ').filter_map(|part| part.parse().ok());
    let lightness = numbers.next().unwrap_or_default();
    let chroma = numbers.next().unwrap_or_default();
    let hue = numbers.next().unwrap_or_default();
    oklch(lightness, chroma, hue)
}

pub fn mesh_of(seed: &str) -> MeshStyle {
    let found = lights::mesh_of(seed);
    let body = color_of(&found.mesh);
    mesh_in(body, seed)
}

pub fn mesh_in(color: impl Into<Hsla>, seed: &str) -> MeshStyle {
    let found = lights::mesh_of(seed);
    MeshStyle {
        mesh: color.into(),
        key: place_of(found.key),
        shade: place_of(found.shade),
        rim: place_of(found.rim),
        photo: photo_of(PART, seed),
    }
}
