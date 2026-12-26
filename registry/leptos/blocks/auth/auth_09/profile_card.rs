use leptos::prelude::*;

use crate::components::ui::avatar::Avatar;
use crate::components::ui::badge::{Badge, BadgeVariant};

use super::data::handle_of;

const CARD: &str = "bg-card hairline-ring ring-border w-full max-w-xs overflow-hidden rounded-xl p-6 shadow-md shadow-black/5";

const LINE: &str = "bg-foreground/[0.07] block h-3 rounded-full";

const ARRIVE: &str = "transition-[opacity,translate] duration-200 ease-(--ease-out-strong) starting:translate-y-1 starting:opacity-0 motion-reduce:starting:translate-y-0";

fn topic_view(topic: &'static str) -> impl IntoView {
    view! {
        <span class=ARRIVE>
            <Badge variant=BadgeVariant::Secondary>{topic}</Badge>
        </span>
    }
}

#[component]
pub fn ProfileCard(
    name: RwSignal<String>,
    headline: RwSignal<String>,
    topics: RwSignal<Vec<&'static str>>,
) -> impl IntoView {
    let shown_name = Signal::derive(move || name.with(|name| name.trim().to_string()));
    let shown_headline = move || headline.with(|headline| headline.trim().to_string());
    let handle = move || {
        let handle = shown_name.with(|name| handle_of(name));
        format!("@{handle}")
    };
    let has_name = Memo::new(move |_| shown_name.with(|name| !name.is_empty()));
    let has_headline = Memo::new(move |_| !shown_headline().is_empty());

    let portrait = move || {
        if has_name.get() {
            return view! { <Avatar seed=shown_name class="size-20" /> }.into_any();
        }
        view! { <span class="bg-foreground/[0.06] size-20 rounded-full"></span> }.into_any()
    };
    let name_lines = move || {
        if has_name.get() {
            return view! {
                <p class=ARRIVE>
                    <span class="block max-w-60 truncate text-base font-semibold">
                        {move || shown_name.get()}
                    </span>
                    <span class="text-muted-foreground block max-w-60 truncate text-xs">
                        {handle}
                    </span>
                </p>
            }
            .into_any();
        }
        view! {
            <span class=LINE style="width:55%"></span>
            <span class=LINE style="width:35%"></span>
        }
        .into_any()
    };
    let headline_lines = move || {
        if has_headline.get() {
            return view! { <p class="w-full text-[13px] text-pretty break-words">{shown_headline}</p> }
                .into_any();
        }
        view! {
            <span class=LINE style="width:85%"></span>
            <span class=LINE style="width:60%"></span>
        }
        .into_any()
    };
    let topic_badges = move || {
        let chosen = topics.get();
        let has_topics = !chosen.is_empty();
        if has_topics {
            return chosen.into_iter().map(topic_view).collect_view().into_any();
        }
        view! {
            <span class="bg-foreground/[0.07] h-5 w-14 rounded-full"></span>
            <span class="bg-foreground/[0.07] h-5 w-18 rounded-full"></span>
        }
        .into_any()
    };

    view! {
        <div class=CARD>
            <div class="flex flex-col items-center gap-4 text-center">
                {portrait}
                <div class="flex min-h-11 w-full flex-col items-center justify-center gap-1.5">
                    {name_lines}
                </div>
                <div class="flex min-h-10 w-full flex-col items-center justify-center gap-1.5">
                    {headline_lines}
                </div>
                <div class="flex min-h-6 flex-wrap justify-center gap-1.5">{topic_badges}</div>
            </div>
        </div>
    }
}
