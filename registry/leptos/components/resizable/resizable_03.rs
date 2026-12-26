use leptos::ev;
use leptos::prelude::*;
use ndekoui_leptos::cn;

use crate::components::ui::badge::{Badge, BadgeVariant};
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::components::ui::resizable::{
    PanelRule, ResizableGroup, ResizableHandle, ResizablePanel, use_panels,
};
use crate::components::ui::textarea::Textarea;

const FRAME: &str =
    "bg-background hairline-ring ring-border w-full min-w-0 max-w-3xl rounded-2xl p-1";

const SHEET: &str = "bg-card hairline-ring ring-border h-80 overflow-hidden rounded-xl shadow-[0_1px_2px_rgb(0_0_0/0.04)]";

const PASSAGE: &str = "focus-visible:ring-ring/25 cursor-pointer rounded-lg px-2.5 py-2 text-left text-[13px] leading-relaxed transition-colors duration-150 outline-none focus-visible:ring-[3px]";

const PANELS: [PanelRule; 2] = [
    PanelRule::new(50.0).min(30.0).collapses_to(0.0),
    PanelRule::new(50.0).min(30.0),
];

const SOURCE_PANEL: usize = 0;

#[derive(Clone, Debug, PartialEq)]
struct Passage {
    source: &'static str,
    draft: String,
    is_approved: bool,
}

fn passage_of(source: &'static str, draft: &str, is_approved: bool) -> Passage {
    Passage {
        source,
        draft: draft.to_string(),
        is_approved,
    }
}

fn first_passages() -> Vec<Passage> {
    vec![
        passage_of(
            "La navette quitte le quai toutes les vingt minutes.",
            "The shuttle leaves the pier every twenty minutes.",
            true,
        ),
        passage_of(
            "Gardez votre billet jusqu'à la sortie.",
            "Keep your ticket until the exit.",
            false,
        ),
        passage_of("En cas de vent fort, la terrasse est fermée.", "", false),
    ]
}

fn progress_text_of(passages: &[Passage]) -> String {
    let approved = passages
        .iter()
        .filter(|passage| passage.is_approved)
        .count();
    let count = passages.len();
    format!("{approved} of {count} approved")
}

fn next_open_of(passages: &[Passage], from: usize) -> usize {
    let count = passages.len();
    let mut order = (1..=count).map(|step| (from + step) % count);
    let next = order.find(|index| !passages[*index].is_approved);
    next.unwrap_or(from)
}

fn tone_of(is_picked: bool) -> &'static str {
    if is_picked {
        return "bg-primary/10";
    }
    "hover:bg-foreground/[0.03]"
}

fn state_label_of(passage: &Passage) -> &'static str {
    if passage.is_approved {
        return "Approved";
    }
    if passage.draft.trim().is_empty() {
        return "To translate";
    }
    "To check"
}

fn state_tone_of(passage: &Passage) -> BadgeVariant {
    if passage.is_approved {
        return BadgeVariant::Success;
    }
    BadgeVariant::Secondary
}

fn focus_label_of(is_collapsed: bool) -> &'static str {
    if is_collapsed {
        return "Show the source";
    }
    "Hide the source"
}

fn approve_label_of(is_approved: bool) -> &'static str {
    if is_approved {
        return "Reopen";
    }
    "Approve and go on"
}

#[component]
pub fn Resizable03() -> impl IntoView {
    let layout = use_panels(&PANELS);
    let passages = RwSignal::new(first_passages());
    let picked = RwSignal::new(1_usize);
    let current = Memo::new(move |_| passages.with(|passages| passages[picked.get()].clone()));
    let draft = Signal::derive(move || current.with(|current| current.draft.clone()));
    let is_blank = Signal::derive(move || draft.with(|draft| draft.trim().is_empty()));
    let progress = move || passages.with(|passages| progress_text_of(passages));
    let focus_label = move || focus_label_of(layout.is_collapsed(SOURCE_PANEL));
    let approve = move |_: ev::MouseEvent| {
        let index = picked.get_untracked();
        let was_approved = passages.with_untracked(|passages| passages[index].is_approved);
        passages.update(|passages| passages[index].is_approved = !was_approved);
        if !was_approved {
            let next = passages.with_untracked(|passages| next_open_of(passages, index));
            picked.set(next);
        }
    };
    let write = move |next: String| {
        passages.update(|passages| {
            let passage = &mut passages[picked.get_untracked()];
            passage.draft = next;
            passage.is_approved = false;
        });
    };
    let sources = first_passages().into_iter().enumerate();
    let rows = sources.map(move |(index, passage)| {
        let is_on = move || picked.get() == index;
        view! {
            <li>
                <button
                    type="button"
                    aria-pressed=move || is_on().to_string()
                    class=move || cn(&["w-full", PASSAGE, tone_of(is_on())])
                    on:click=move |_| picked.set(index)
                >
                    {passage.source}
                </button>
            </li>
        }
    });
    let badge_tone = Signal::derive(move || current.with(state_tone_of));
    view! {
        <section aria-label="Translation" class=FRAME>
            <div class=SHEET>
                <ResizableGroup layout=layout>
                    <ResizablePanel index=0 class="overflow-y-auto">
                        <ol class="flex min-w-40 flex-col gap-1 p-2" lang="fr">
                            {rows.collect_view()}
                        </ol>
                    </ResizablePanel>
                    <ResizableHandle index=0 label="Width of the source text" with_grip=true />
                    <ResizablePanel index=1 class="flex flex-col gap-3 overflow-y-auto p-3">
                        <div class="flex items-center justify-between gap-2">
                            <p class="text-muted-foreground text-xs tabular-nums">
                                {move || format!("Passage {}", picked.get() + 1)}
                            </p>
                            <Badge variant=badge_tone>
                                {move || current.with(state_label_of)}
                            </Badge>
                        </div>
                        <Textarea
                            class="min-h-28 flex-1 resize-none leading-relaxed"
                            value=draft
                            on_value_change=write
                            attr:aria-label="English text"
                            attr:placeholder="Write the English text"
                        />
                        <Button disabled=is_blank on_click=approve>
                            {move || current.with(|current| approve_label_of(current.is_approved))}
                        </Button>
                    </ResizablePanel>
                </ResizableGroup>
            </div>
            <div class="flex flex-wrap items-center gap-2 px-3 py-1.5">
                <p
                    aria-live="polite"
                    class="text-muted-foreground flex-1 text-xs tabular-nums"
                >
                    {progress}
                </p>
                <Button
                    variant=ButtonVariant::Ghost
                    size=ButtonSize::Sm
                    on_click=move |_: ev::MouseEvent| layout.toggle(SOURCE_PANEL)
                >
                    {focus_label}
                </Button>
                <Button
                    variant=ButtonVariant::Ghost
                    size=ButtonSize::Sm
                    on_click=move |_: ev::MouseEvent| layout.reset()
                >
                    "Even columns"
                </Button>
            </div>
        </section>
    }
}
