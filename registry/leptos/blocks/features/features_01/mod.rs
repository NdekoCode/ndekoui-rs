pub mod data;
pub mod feature_media;

use leptos::prelude::*;
use ndekoui_leptos::cn;
use ndekoui_leptos::icons::{ChevronRightIcon, IconProps};

use crate::components::ui::button::{Button, ButtonVariant};

use self::data::{FeatureRow, ROWS, SECTION};
use self::feature_media::FeatureMedia;

fn is_media_first(index: i32) -> bool {
    index % 2 == 1
}

/// `class` when `is_set`, else nothing, as `is_set && class` gives `cn`.
fn class_when(is_set: bool, class: &'static str) -> &'static str {
    if is_set {
        return class;
    }
    ""
}

fn row_of((index, row): (i32, &FeatureRow)) -> impl IntoView + use<> {
    let glyph = (row.icon)(IconProps::builder().build());
    let text = row.link_label;
    let class = cn(&[class_when(is_media_first(index), "lg:order-first")]);
    let id = row.id;
    view! {
        <li class="grid items-center gap-8 lg:grid-cols-2 lg:gap-16">
            <div class="flex flex-col items-start gap-4">
                <span
                    class="keycap-3d text-muted-foreground flex size-9 items-center justify-center rounded-lg"
                >
                    {glyph}
                </span>
                <h3 class="text-xl font-semibold text-balance">{row.title}</h3>
                <p class="text-muted-foreground max-w-md text-sm leading-relaxed text-pretty">
                    {row.description}
                </p>
                <Button variant=ButtonVariant::Link class="h-auto px-0" href="#">
                    {text}
                    <ChevronRightIcon class="size-3.5" />
                </Button>
            </div>
            <div class=class>
                <FeatureMedia id=id />
            </div>
        </li>
    }
}

/// Three rows that swap sides on wide screens, each pairing a short text with
/// an invoice, a reminder list or a payment list drawn from primitives.
#[component]
pub fn Features01() -> impl IntoView {
    let rows = (0..).zip(ROWS.iter()).map(row_of);
    let rows = rows.collect_view();
    view! {
        <section class="px-4 py-16 sm:px-6 sm:py-24 lg:px-8">
            <div class="mx-auto flex max-w-6xl flex-col gap-14 sm:gap-20">
                <div class="flex max-w-2xl flex-col gap-3">
                    <h2 class="text-2xl font-semibold text-balance sm:text-3xl">{SECTION.title}</h2>
                    <p class="text-muted-foreground text-base text-pretty">{SECTION.description}</p>
                </div>
                <ul class="flex flex-col gap-16 sm:gap-24">{rows}</ul>
            </div>
        </section>
    }
}
