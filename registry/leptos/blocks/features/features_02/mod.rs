pub mod data;

use leptos::prelude::*;
use ndekoui_leptos::icons::IconProps;

use crate::components::ui::kbd::Kbd;

use self::data::{FEATURES, Feature, SECTION};

fn feature_of(feature: &Feature) -> impl IntoView + use<> {
    let glyph = (feature.icon)(IconProps::builder().build());
    let shortcut = feature.shortcut.map(|shortcut| {
        view! {
            <Kbd class="ms-auto">
                <span class="sr-only">"Shortcut"</span>
                {shortcut}
            </Kbd>
        }
    });
    view! {
        <li class="flex flex-col gap-3">
            <div class="flex items-center gap-3">
                <span
                    class="keycap-3d text-muted-foreground flex size-9 shrink-0 items-center justify-center rounded-lg"
                >
                    {glyph}
                </span>
                <h3 class="text-sm font-medium">{feature.title}</h3>
                {shortcut}
            </div>
            <p class="text-muted-foreground text-[13px] leading-relaxed text-pretty">
                {feature.description}
            </p>
        </li>
    }
}

/// A split heading above six short items, each led by a key cap icon tile, two
/// of them with their shortcut.
#[component]
pub fn Features02() -> impl IntoView {
    let features = FEATURES.iter().map(feature_of);
    let features = features.collect_view();
    view! {
        <section class="px-4 py-16 sm:px-6 sm:py-24 lg:px-8">
            <div class="mx-auto flex max-w-6xl flex-col gap-12 sm:gap-16">
                <div class="grid gap-4 md:grid-cols-2 md:items-end md:gap-12">
                    <div class="flex flex-col gap-3">
                        <p class="text-primary-ink text-xs font-medium">{SECTION.eyebrow}</p>
                        <h2 class="text-2xl font-semibold text-balance sm:text-3xl">
                            {SECTION.title}
                        </h2>
                    </div>
                    <p
                        class="text-muted-foreground max-w-md text-base text-pretty md:justify-self-end"
                    >
                        {SECTION.description}
                    </p>
                </div>
                <ul class="grid gap-x-10 gap-y-10 sm:grid-cols-2 lg:grid-cols-3">{features}</ul>
            </div>
        </section>
    }
}
