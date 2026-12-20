use crate::seeded::{hash_of, picked_from};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct Lights {
    key: &'static str,
    shade: &'static str,
    rim: &'static str,
}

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

const HUES: [u32; 10] = [15, 45, 70, 160, 190, 220, 250, 280, 310, 340];

const HUE_MIX: u32 = 0x22bf_b891;
const UINT32_RANGE: f64 = 4_294_967_296.0;

const HUE_DRIFT: u32 = 7;

const DRIFT_SPAN: u32 = HUE_DRIFT * 2 + 1;

const DRIFT_SHIFT: u32 = 13;
const LIGHTS_SHIFT: u32 = 9;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct MeshStyle {
    pub mesh: String,
    pub key: &'static str,
    pub shade: &'static str,
    pub rim: &'static str,
}

impl MeshStyle {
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

pub fn mesh_of(seed: &str) -> MeshStyle {
    let hash = hash_of(seed);
    let hue = hue_of(hash);
    let body = format!("oklch(0.77 0.125 {hue})");
    let lights = lights_of(hash);
    style_of(body, lights)
}

pub fn mesh_in(color: &str, seed: &str) -> MeshStyle {
    let hash = hash_of(seed);
    let lights = lights_of(hash);
    let body = color.to_string();
    style_of(body, lights)
}
