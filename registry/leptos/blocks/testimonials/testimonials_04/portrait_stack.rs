use leptos::prelude::*;
use ndekoui_leptos::cn;

use crate::components::ui::avatar::Avatar;
use crate::components::ui::company_mark::CompanyMark;

use super::data::{STORIES, Story};

const LAYER: &str = "absolute inset-0 transition-opacity duration-500 ease-(--ease-out-strong)";

const BADGE: &str = "bg-card/90 hairline-ring ring-border dark:bg-popover/90 absolute start-3 bottom-3 flex max-w-[calc(100%-1.5rem)] items-center gap-2 rounded-lg py-1.5 ps-1.5 pe-2.5 text-xs font-medium shadow-[0_1px_2px_rgb(0_0_0/0.06)]";

fn layer_tone_of(is_active: bool) -> &'static str {
    if is_active {
        return "opacity-100";
    }
    "opacity-0"
}

fn layer_of(story: &'static Story, active_id: Signal<&'static str>) -> impl IntoView {
    let person = &story.person;
    let class = move || {
        let is_active = active_id.get() == story.id;
        let tone = layer_tone_of(is_active);
        cn(&[LAYER, tone])
    };
    view! {
        <div class=class>
            <Avatar seed=person.name class="size-full rounded-2xl" />
            <span class=BADGE>
                <CompanyMark seed=person.company.to_string() />
                <span class="truncate">{person.company}</span>
            </span>
        </div>
    }
}

/// Every portrait is laid out at once and only the current one is opaque, so a change of person
/// is an opacity crossfade on the compositor and the frame never changes size.
#[component]
pub fn PortraitStack(#[prop(into)] active_id: Signal<&'static str>) -> impl IntoView {
    let layers = STORIES.iter().map(|story| layer_of(story, active_id));
    let layers = layers.collect_view();
    view! {
        <div aria-hidden="true" class="relative aspect-[3/2] w-full @3xl:aspect-[4/5]">
            {layers}
        </div>
    }
}
