use ndekoui_gpui::motion::Look as LetterLook;
use ndekoui_gpui::motion::{SpringOptions, Transition};
use ndekoui_gpui::prelude::*;
use ndekoui_gpui::seeded::hash_of;
use ndekoui_gpui::time::now_ms;

use crate::components::core::text_effect::{TextEffect, TextEffectPer, TextEffectVariants};

const TEXT_COLOR_TOKENS: [&str; 5] = [
    "var(--primary-ink)",
    "var(--info-foreground)",
    "var(--success-foreground)",
    "var(--warning-foreground)",
    "var(--destructive-ink)",
];

const SPRING: Transition = Transition::Spring(SpringOptions::physical(200.0, 12.0, 1.0));

const SEGMENT_COUNT: usize = 9;

fn random_share(name: &str) -> f64 {
    let now = now_ms();
    let seed = format!("{name}-{now}");
    let hash = hash_of(&seed);
    f64::from(hash) / f64::from(u32::MAX)
}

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

fn hidden_look_of(index: usize) -> LetterLook {
    let y = random_offset(&format!("{index}-y"), 50.0);
    let rotate = random_offset(&format!("{index}-rotate"), 45.0);
    let color = picked_color(&format!("{index}-color"));
    LetterLook {
        opacity: Some(0.0),
        y: Some(y),
        rotate: Some(rotate),
        scale: Some(0.3),
        color: Some(color),
        ..LetterLook::NONE
    }
}

fn random_variants() -> TextEffectVariants {
    let hidden = (0..SEGMENT_COUNT).map(hidden_look_of).collect();
    TextEffectVariants {
        hidden,
        visible: LetterLook {
            opacity: Some(1.0),
            y: Some(0.0),
            rotate: Some(0.0),
            scale: Some(1.0),
            color: Some(picked_color("visible")),
            ..LetterLook::NONE
        },
        transition: Some(SPRING),
        stagger: Some(0.05),
        ..TextEffectVariants::default()
    }
}

pub struct TextEffectWithCustomVariants {
    key: Key,
}

component!(TextEffectWithCustomVariants);
ndekoui_gpui::default_new!(TextEffectWithCustomVariants);

#[allow(dead_code)]
impl TextEffectWithCustomVariants {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for TextEffectWithCustomVariants {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let variants = use_hook(window, cx, random_variants);

        TextEffect::new()
            .text("Animate your ideas with ndekoui")
            .per(TextEffectPer::Word)
            .variants(variants)
    }
}
