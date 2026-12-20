//! `app/docs/text-effect/text-effect-variants.tsx` of ndekoui.

use dioxus::prelude::*;
use ndekoui_dioxus::motion::{Look, SpringOptions, Transition};
use ndekoui_dioxus::seeded::hash_of;
use ndekoui_dioxus::time::now_ms;

use crate::components::core::text_effect::{TextEffect, TextEffectPer, TextEffectVariants};

const TEXT_COLOR_TOKENS: [&str; 5] = [
    "var(--primary-ink)",
    "var(--info-foreground)",
    "var(--success-foreground)",
    "var(--warning-foreground)",
    "var(--destructive-ink)",
];

const SPRING: Transition = Transition::Spring(SpringOptions::physical(200.0, 12.0, 1.0));

/// The five words of the text and the four spaces between them.
const SEGMENT_COUNT: usize = 9;

/// A number from 0 to 1 that changes with each visit.
fn random_share(name: &str) -> f64 {
    let now = now_ms();
    let seed = format!("{name}-{now}");
    let hash = hash_of(&seed);
    f64::from(hash) / f64::from(u32::MAX)
}

/// A number up to `reach` away from 0, on either side.
fn random_offset(name: &str, reach: f64) -> f64 {
    let share = random_share(name);
    let width = reach * 2.0;
    share * width - reach
}

fn picked_color(name: &str) -> &'static str {
    let place = random_share(name) * TEXT_COLOR_TOKENS.len() as f64;
    let color = TEXT_COLOR_TOKENS.get(place as usize);
    color.copied().unwrap_or(TEXT_COLOR_TOKENS[0])
}

fn hidden_look_of(index: usize) -> Look {
    let y = random_offset(&format!("{index}-y"), 50.0);
    let rotate = random_offset(&format!("{index}-rotate"), 45.0);
    let color = picked_color(&format!("{index}-color"));
    Look {
        opacity: Some(0.0),
        y: Some(y),
        rotate: Some(rotate),
        scale: Some(0.3),
        color: Some(color),
        ..Look::NONE
    }
}

fn random_variants() -> TextEffectVariants {
    let hidden = (0..SEGMENT_COUNT).map(hidden_look_of).collect();
    TextEffectVariants {
        hidden,
        visible: Look {
            opacity: Some(1.0),
            y: Some(0.0),
            rotate: Some(0.0),
            scale: Some(1.0),
            color: Some(picked_color("visible")),
            ..Look::NONE
        },
        transition: Some(SPRING),
        stagger: Some(0.05),
        ..TextEffectVariants::default()
    }
}

#[component]
pub fn TextEffectWithCustomVariants() -> Element {
    let variants = use_hook(random_variants);

    rsx! {
        TextEffect {
            text: "Animate your ideas with ndekoui",
            per: TextEffectPer::Word,
            variants,
        }
    }
}
