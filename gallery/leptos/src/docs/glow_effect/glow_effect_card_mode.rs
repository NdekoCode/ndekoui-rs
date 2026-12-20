//! The publish card of ndekoui's Glow Effect page, as
//! `app/docs/glow-effect/glow-effect-card-mode.tsx` draws it: the card
//! glows while it publishes.

use leptos::prelude::*;

use crate::components::core::glow_effect::{GlowEffect, GlowEffectBlur, GlowEffectMode};
use crate::components::core::text_morph::{TextMorph, TextMorphAs};
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};

const TOKEN_COLORS: [&str; 3] = ["var(--primary)", "var(--success)", "var(--warning)"];

const FADE: &str = "transition:opacity 200ms cubic-bezier(0.23, 1, 0.32, 1)";

fn label_of(is_visible: bool) -> String {
    if is_visible {
        return "Publishing...".to_string();
    }
    "Publish".to_string()
}

#[component]
pub fn GlowEffectCardMode() -> impl IntoView {
    let is_visible = RwSignal::new(false);
    let is_mounted = RwSignal::new(false);
    // As motion does, the server draws the glow without an opacity, and it
    // fades out once the page has it.
    Effect::new(move |_| {
        request_animation_frame(move || {
            let _ = is_mounted.try_set(true);
        });
    });
    let glow_style = move || {
        if !is_mounted.get() {
            return None;
        }
        let opacity = u8::from(is_visible.get());
        Some(format!("opacity:{opacity};{FADE}"))
    };
    let label = Signal::derive(move || label_of(is_visible.get()));
    let toggle = move |_| is_visible.update(|visible| *visible = !*visible);
    let colors = TOKEN_COLORS.map(str::to_string);

    view! {
        <div class="relative h-[200px] w-[300px]">
            <div class="pointer-events-none absolute inset-0" style=glow_style>
                <GlowEffect
                    colors=colors
                    mode=GlowEffectMode::ColorShift
                    blur=GlowEffectBlur::Medium
                    duration=4.0
                />
            </div>
            <div class="bg-card hairline-ring ring-border relative flex h-full flex-col justify-between rounded-xl px-4 py-3">
                <div class="flex flex-col">
                    <span class="text-foreground text-sm font-medium">"Release notes 2.4"</span>
                    <span class="text-muted-foreground text-xs">
                        "Draft, edited 4 minutes ago"
                    </span>
                </div>
                <div class="flex justify-end">
                    <Button
                        variant=ButtonVariant::Outline
                        size=ButtonSize::Sm
                        on_click=Callback::new(toggle)
                    >
                        <TextMorph r#as=TextMorphAs::Span text=label />
                    </Button>
                </div>
            </div>
        </div>
    }
}
