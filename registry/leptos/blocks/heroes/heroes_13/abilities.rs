use leptos::prelude::*;
use ndekoui_leptos::icons::ArrowRightIcon;

use crate::components::ui::button::{Button, ButtonVariant};

use super::ability_draft::DraftDemo;
use super::ability_notes::NotesDemo;
use super::ability_plan::PlanDemo;
use super::data::{ABILITIES, ABILITIES_ANCHOR, ABILITIES_SECTION, AbilityId};

fn is_media_first(index: usize) -> bool {
    index % 2 == 1
}

fn media_class_of(index: usize) -> &'static str {
    if is_media_first(index) {
        return "lg:order-first";
    }
    ""
}

/// `DEMOS[id]`.
fn demo_of(id: AbilityId) -> AnyView {
    match id {
        AbilityId::Plan => view! { <PlanDemo /> }.into_any(),
        AbilityId::Draft => view! { <DraftDemo /> }.into_any(),
        AbilityId::Promises => view! { <NotesDemo /> }.into_any(),
    }
}

#[component]
fn AbilityDemo(id: AbilityId) -> impl IntoView {
    view! {
        <div class="bg-foreground/[0.03] flex min-h-72 items-center justify-center rounded-2xl p-4 sm:p-10">
            {demo_of(id)}
        </div>
    }
}

/// The three abilities, each beside a small demonstration that plays on
/// sample data.
#[component]
pub fn Abilities() -> impl IntoView {
    let rows = ABILITIES.iter().enumerate().map(|(index, ability)| {
        view! {
            <li class="grid grid-cols-1 items-center gap-8 lg:grid-cols-2 lg:gap-16">
                <div class="flex flex-col items-start gap-4">
                    <h3 class="text-xl font-semibold text-balance">{ability.title}</h3>
                    <p class="text-muted-foreground max-w-md text-sm leading-relaxed text-pretty">
                        {ability.description}
                    </p>
                    <Button variant=ButtonVariant::Link class="h-auto px-0" href="#">
                        {ability.link_label}
                        <ArrowRightIcon class="size-3.5" />
                    </Button>
                </div>
                <div class=media_class_of(index)>
                    <AbilityDemo id=ability.id />
                </div>
            </li>
        }
    });
    let abilities = rows.collect_view();

    view! {
        <section id=ABILITIES_ANCHOR class="px-4 py-16 sm:px-6 sm:py-24 lg:px-8">
            <div class="mx-auto flex max-w-6xl flex-col gap-14 sm:gap-20">
                <div class="flex max-w-2xl flex-col gap-3">
                    <h2 class="text-2xl font-semibold text-balance sm:text-3xl">
                        {ABILITIES_SECTION.title}
                    </h2>
                    <p class="text-muted-foreground text-base text-pretty">
                        {ABILITIES_SECTION.description}
                    </p>
                </div>
                <ul class="flex flex-col gap-16 sm:gap-24">{abilities}</ul>
            </div>
        </section>
    }
}
