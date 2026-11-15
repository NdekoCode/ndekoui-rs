//! The gradient that stands for a name with no picture: a hue and a light
//! drawn from the name, or a colour that already means something. The math
//! of ndekoui's `lib/mesh.ts`, value for value: the `mesh-fill` utility of
//! the theme reads the custom properties it gives.
//!
//! ```
//! use ndekoui_core::mesh::mesh_of;
//!
//! let mesh = mesh_of("Lena Fischer");
//! assert_eq!(
//!     mesh.css(),
//!     "--mesh:oklch(0.77 0.125 225);--mesh-key:40% 87%;--mesh-shade:62% 6%;--mesh-rim:3% 33%",
//! );
//! ```

use crate::seeded::{hash_of, picked_from};

/// Where the three lights of a picture stand, as CSS positions.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct Lights {
    key: &'static str,
    shade: &'static str,
    rim: &'static str,
}

/// One arrangement of the three lights, turned twelve times around the
/// centre.
const LIGHTS: [Lights; 12] = [
    Lights {
        key: "23% 23%",
        shade: "83% 83%",
        rim: "88% 18%",
    },
    Lights {
        key: "40% 13%",
        shade: "62% 94%",
        rim: "99% 41%",
    },
    Lights {
        key: "60% 13%",
        shade: "38% 94%",
        rim: "97% 67%",
    },
    Lights {
        key: "77% 23%",
        shade: "17% 83%",
        rim: "82% 88%",
    },
    Lights {
        key: "87% 40%",
        shade: "6% 62%",
        rim: "59% 99%",
    },
    Lights {
        key: "87% 60%",
        shade: "6% 38%",
        rim: "33% 97%",
    },
    Lights {
        key: "77% 77%",
        shade: "17% 17%",
        rim: "12% 82%",
    },
    Lights {
        key: "60% 87%",
        shade: "38% 6%",
        rim: "1% 59%",
    },
    Lights {
        key: "40% 87%",
        shade: "62% 6%",
        rim: "3% 33%",
    },
    Lights {
        key: "23% 77%",
        shade: "83% 17%",
        rim: "18% 12%",
    },
    Lights {
        key: "13% 60%",
        shade: "94% 38%",
        rim: "41% 1%",
    },
    Lights {
        key: "13% 40%",
        shade: "94% 62%",
        rim: "67% 3%",
    },
];

/// Hues that stay clean under the three lights, two for each of five
/// families (coral, amber, mint, blue, violet), so a list of people never
/// reads as one colour. Yellow-greens are left out: they turn muddy under a
/// warm light.
const HUES: [u32; 10] = [15, 45, 70, 160, 190, 220, 250, 280, 310, 340];

/// An odd multiplier: names that differ by a few letters land far apart in
/// the list of hues.
const HUE_MIX: u32 = 0x22bf_b891;
const UINT32_RANGE: f64 = 4_294_967_296.0;

/// A name drifts a few degrees around its hue, so two names on the same hue
/// still differ.
const HUE_DRIFT: u32 = 7;

/// How many degrees a drift spans, from one side of the hue to the other.
const DRIFT_SPAN: u32 = HUE_DRIFT * 2 + 1;

/// The drift and the lights are read from different bits of the hash.
const DRIFT_SHIFT: u32 = 13;
const LIGHTS_SHIFT: u32 = 9;

/// The custom properties the `mesh-fill` utility reads: ndekoui's
/// `MeshStyle`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct MeshStyle {
    /// `--mesh`: the colour of the body.
    pub mesh: String,
    /// `--mesh-key`: where the key light stands.
    pub key: &'static str,
    /// `--mesh-shade`: where the shade falls.
    pub shade: &'static str,
    /// `--mesh-rim`: where the rim light stands.
    pub rim: &'static str,
}

impl MeshStyle {
    /// The four properties as an inline style, in ndekoui's order, as React
    /// writes them: `--mesh:…;--mesh-key:…;--mesh-shade:…;--mesh-rim:…`.
    pub fn css(&self) -> String {
        let Self {
            mesh,
            key,
            shade,
            rim,
        } = self;
        format!("--mesh:{mesh};--mesh-key:{key};--mesh-shade:{shade};--mesh-rim:{rim}")
    }
}

/// The hue a hash lands on, with its drift.
fn hue_of(hash: u32) -> u32 {
    let mixed = hash.wrapping_mul(HUE_MIX);
    let position = f64::from(mixed) / UINT32_RANGE;
    let count = HUES.len() as f64;
    let scaled = position * count;
    let index = scaled.floor() as usize;
    let shifted = hash >> DRIFT_SHIFT;
    let drift = shifted % DRIFT_SPAN;
    let base = HUES[index];
    let drifted = base + drift;
    drifted - HUE_DRIFT
}

/// The lights a hash picks. The list is never empty, so the first
/// arrangement only stands in for a pick that cannot fail.
fn lights_of(hash: u32) -> Lights {
    let picked = picked_from(&LIGHTS, hash, LIGHTS_SHIFT);
    let lights = picked.copied();
    lights.unwrap_or(LIGHTS[0])
}

fn style_of(body: String, lights: Lights) -> MeshStyle {
    MeshStyle {
        mesh: body,
        key: lights.key,
        shade: lights.shade,
        rim: lights.rim,
    }
}

/// The picture of a name: a soft hue of its own, lit from a side of its
/// own.
pub fn mesh_of(seed: &str) -> MeshStyle {
    let hash = hash_of(seed);
    let hue = hue_of(hash);
    let body = format!("oklch(0.77 0.125 {hue})");
    let lights = lights_of(hash);
    style_of(body, lights)
}

/// The same picture in a colour that already means something: a series
/// slot, the colour of a team. The lights still come from `seed`; ndekoui's
/// `meshIn(color)` draws them from the colour itself, which is
/// `mesh_in(color, color)`.
pub fn mesh_in(color: &str, seed: &str) -> MeshStyle {
    let hash = hash_of(seed);
    let lights = lights_of(hash);
    let body = color.to_string();
    style_of(body, lights)
}
