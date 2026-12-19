pub mod data;
pub mod quote_card;
pub mod theme_picker;

use leptos::html::Section;
use leptos::prelude::*;
use ndekoui_leptos::icons::QuoteIcon;

use crate::components::hooks::use_autoplay::{AutoplayOptions, AutoplayStep, use_autoplay};
use crate::components::lib::demonstration::{PRESS_LEAD_MS, use_press};
use crate::components::ui::badge::{Badge, BadgeVariant};
use crate::components::ui::live_region::LiveRegion;

use self::data::{QUOTES, SECTION, ThemeChoice, ThemeId};
use self::quote_card::QuoteCard;
use self::theme_picker::{ThemePicker, spoken_line_of};

const DEMO_THEMES: [ThemeChoice; 4] = [
    ThemeChoice::Theme(ThemeId::Replies),
    ThemeChoice::Theme(ThemeId::Handoffs),
    ThemeChoice::Theme(ThemeId::Setup),
    ThemeChoice::All,
];

const FIRST_PICK_MS: f64 = 2200.0;

const READ_MS: f64 = 3400.0;

const LOOP_AFTER_MS: f64 = 2600.0;

fn delay_before_pick(index: usize) -> f64 {
    if index == 0 {
        return FIRST_PICK_MS;
    }
    READ_MS
}

/// The demonstration presses each theme in turn, then lights it.
fn demo_steps_of(press: Callback<ThemeChoice>, theme: RwSignal<ThemeChoice>) -> Vec<AutoplayStep> {
    let mut steps = Vec::new();
    for (index, choice) in DEMO_THEMES.into_iter().enumerate() {
        let after = delay_before_pick(index);
        steps.push(AutoplayStep::new(after, move || press.run(choice)));
        steps.push(AutoplayStep::new(PRESS_LEAD_MS as f64, move || {
            theme.set(choice)
        }));
    }
    steps
}

/// A wall of customer quotes over a theme picker: picking a theme lights the phrase each
/// matching quote is about and quiets the others.
#[component]
pub fn Testimonials01() -> impl IntoView {
    let theme = RwSignal::new(ThemeChoice::All);
    let message = RwSignal::new(String::new());
    let (pressed, press) = use_press::<ThemeChoice>();
    let start_over = move || theme.set(ThemeChoice::All);
    let options = AutoplayOptions::new()
        .loop_after(LOOP_AFTER_MS)
        .on_reset(start_over);
    let autoplay = use_autoplay::<Section>(demo_steps_of(press, theme), options);
    let pick = Callback::new(move |choice: ThemeChoice| {
        theme.set(choice);
        message.set(spoken_line_of(choice));
    });
    view! {
        <section node_ref=autoplay.node_ref class="@container">
            <div class="mx-auto flex max-w-6xl flex-col gap-10 px-4 py-16 @2xl:px-6 @2xl:py-24 @5xl:px-8">
                <header class="flex max-w-2xl flex-col gap-3">
                    <p class="text-primary-ink flex items-center gap-1.5 text-[13px] font-medium">
                        <QuoteIcon class="size-4" />
                        {SECTION.label}
                    </p>
                    <h2 class="text-2xl font-semibold text-balance @2xl:text-3xl">
                        {SECTION.title}
                    </h2>
                    <p class="text-muted-foreground text-base text-pretty">{SECTION.lead}</p>
                </header>
                <div class="flex flex-col gap-5">
                    <div class="flex flex-wrap items-center justify-between gap-3">
                        <ThemePicker value=theme pressed=pressed on_value_change=pick />
                        <Badge variant=BadgeVariant::Secondary>"Sample quotes"</Badge>
                    </div>
                    <div class="columns-1 gap-4 *:mb-4 *:break-inside-avoid @xl:columns-2 @4xl:columns-3">
                        <For each=move || QUOTES.iter() key=|quote| quote.id let:quote>
                            <QuoteCard quote=quote theme=theme />
                        </For>
                    </div>
                </div>
            </div>
            <LiveRegion message=message />
        </section>
    }
}
