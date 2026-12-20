//! The catalogue of primitives, as `app/kit/page.tsx` lays it out: the count,
//! the title and a line about them, then each group in its section.
//!
//! ndekoui's page also holds a switch between the light and the dark theme,
//! built on the segmented tabs, and its line ends by inviting people to use
//! it. Here the site's bar switches the theme, and the line stops before
//! that.

use leptos::prelude::*;

use super::kit_group::KitGroupSection;
use super::{KIT_GROUPS, KitGroup};
use crate::registry::PRIMITIVE_COUNT;
use crate::site::framework_switch::FrameworkSupport;
use crate::site::scroll::scroll_to_named_target;

const PAGE_TITLE: &str = "Primitives - ndekoui";

/// "1 primitive" or "3 primitives", as ndekoui's `countLabel` words a count.
pub fn count_label_of(count: usize, singular: &str, plural: &str) -> String {
    if count == 1 {
        return format!("1 {singular}");
    }
    format!("{count} {plural}")
}

fn section_of(group: &'static KitGroup) -> impl IntoView {
    view! { <KitGroupSection group /> }
}

#[component]
pub fn KitPage() -> impl IntoView {
    document().set_title(PAGE_TITLE);
    let count = count_label_of(PRIMITIVE_COUNT, "primitive", "primitives");
    let sections = KIT_GROUPS.iter().map(section_of);
    let sections = sections.collect_view();
    Effect::new(move |_| scroll_to_named_target());
    view! {
        <div class="flex flex-col gap-14">
            <header class="flex flex-wrap items-end justify-between gap-4">
                <div class="flex flex-col gap-1">
                    <div class="flex flex-wrap items-center gap-x-4 gap-y-1">
                        <p class="text-primary-ink text-xs font-medium">{count}</p>
                        <FrameworkSupport />
                    </div>
                    <h1 class="text-2xl font-semibold text-balance sm:text-3xl">"Primitives"</h1>
                    <p class="text-muted-foreground max-w-xl text-[13px] text-balance">
                        "Each one exists for Leptos and for Dioxus, drawn on one design language. Open the code of any of them to copy it or the command that installs it."
                    </p>
                </div>
            </header>
            {sections}
        </div>
    }
}
