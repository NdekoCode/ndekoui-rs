use leptos::ev;
use leptos::prelude::*;
use ndekoui_leptos::cn;
use ndekoui_leptos::icons::{LockIcon, MegaphoneIcon};

use crate::components::lib::recipes::ControlSize;
use crate::components::ui::badge::{Badge, BadgeVariant};
use crate::components::ui::button::{Button, ButtonSize};
use crate::components::ui::segments::{Segment, Segments};
use crate::components::ui::select::{
    Select, SelectContent, SelectItem, SelectTrigger, SelectValue,
};
use crate::components::ui::switch::Switch;
use crate::components::ui::textarea::Textarea;

use super::parts::looks::CARD;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
enum Stage {
    Looking,
    Found,
    Watching,
    Solved,
}

const STAGES: [Stage; 4] = [Stage::Looking, Stage::Found, Stage::Watching, Stage::Solved];

impl Stage {
    fn name(self) -> &'static str {
        match self {
            Stage::Looking => "Looking into it",
            Stage::Found => "Cause found",
            Stage::Watching => "Watching",
            Stage::Solved => "Solved",
        }
    }

    fn variant(self) -> BadgeVariant {
        match self {
            Stage::Looking => BadgeVariant::Destructive,
            Stage::Found => BadgeVariant::Warning,
            Stage::Watching => BadgeVariant::Info,
            Stage::Solved => BadgeVariant::Success,
        }
    }
}

fn stage_named(name: &str) -> Option<Stage> {
    let mut stages = STAGES.into_iter();
    stages.find(|stage| stage.name() == name)
}

#[derive(Clone, Debug, PartialEq)]
struct Entry {
    id: usize,
    minute: usize,
    author: &'static str,
    text: String,
    stage: Option<Stage>,
    is_public: bool,
}

fn entry(id: usize, minute: usize, author: &'static str, text: &str) -> Entry {
    Entry {
        id,
        minute,
        author,
        text: text.to_string(),
        stage: None,
        is_public: false,
    }
}

fn first_entries() -> Vec<Entry> {
    vec![
        Entry {
            stage: Some(Stage::Looking),
            is_public: true,
            ..entry(
                0,
                0,
                "Milo Brandt",
                "New orders are refused with an empty page.",
            )
        },
        entry(
            1,
            6,
            "Suri Okafor",
            "The payment service answers, but after 40 seconds.",
        ),
        entry(
            2,
            15,
            "Milo Brandt",
            "Turned the card form off. Orders go through with payment at the door.",
        ),
        Entry {
            stage: Some(Stage::Found),
            is_public: true,
            ..entry(
                3,
                31,
                "Suri Okafor",
                "The bank changed its address last night. Our list was a day old.",
            )
        },
        Entry {
            stage: Some(Stage::Watching),
            is_public: true,
            ..entry(
                4,
                52,
                "Ines Varga",
                "The new address is in place and the card form is back.",
            )
        },
    ]
}

const FIRST_MINUTE: usize = 7 * 60 + 12;

const STEP_MINUTES: usize = 9;

const LINE: &str = "bg-border absolute top-7 bottom-0 left-[11px] w-px group-last/entry:hidden";

const DOT: &str = "bg-card hairline-ring ring-border text-muted-foreground relative z-10 flex size-6 shrink-0 items-center justify-center rounded-full [&_svg]:size-3";

#[derive(Clone, Debug, PartialEq)]
struct Incident {
    entries: Vec<Entry>,
    only_public: bool,
    draft: String,
    stage: Stage,
    is_public: bool,
}

impl Incident {
    fn new() -> Self {
        Self {
            entries: first_entries(),
            only_public: false,
            draft: String::new(),
            stage: Stage::Watching,
            is_public: true,
        }
    }

    fn stage_now(&self) -> Stage {
        let mut entries = self.entries.iter().rev();
        let found = entries.find_map(|entry| entry.stage);
        found.unwrap_or(Stage::Looking)
    }

    fn last_minute(&self) -> usize {
        self.entries
            .last()
            .map(|entry| entry.minute)
            .unwrap_or_default()
    }

    fn duration_text(&self) -> String {
        let minutes = self.last_minute();
        if self.stage_now() == Stage::Solved {
            return format!("Lasted {minutes} minutes");
        }
        format!("Open for {minutes} minutes")
    }

    fn shown(&self) -> Vec<Entry> {
        let mut shown = self.entries.clone();
        shown.retain(|entry| entry.is_public || !self.only_public);
        shown
    }

    fn can_post(&self) -> bool {
        !self.draft.trim().is_empty()
    }

    fn post(&mut self) {
        if !self.can_post() {
            return;
        }
        let stage = Some(self.stage).filter(|stage| *stage != self.stage_now());
        let minute = self.last_minute() + STEP_MINUTES;
        let text = self.draft.trim().to_string();
        self.entries.push(Entry {
            id: self.entries.len(),
            minute,
            author: "Ines Varga",
            text,
            stage,
            is_public: self.is_public,
        });
        self.draft = String::new();
    }
}

fn clock_of(minute: usize) -> String {
    let total = FIRST_MINUTE + minute;
    let hours = total / 60 % 24;
    let minutes = total % 60;
    format!("{hours:02}:{minutes:02}")
}

fn segments() -> Vec<Segment> {
    vec![
        Segment::new("all", "Everything"),
        Segment::new("public", "Public updates"),
    ]
}

fn segment_of(only_public: bool) -> String {
    if only_public {
        return "public".to_string();
    }
    "all".to_string()
}

#[component]
fn EntryView(entry: Entry) -> impl IntoView {
    let author = entry.author;
    let is_public = entry.is_public;
    let has_stage = entry.stage.is_some();
    let stage = entry.stage.unwrap_or(Stage::Looking);
    view! {
        <li
            class="group/entry relative flex gap-3 pb-6 transition-[opacity,translate] duration-300 ease-(--ease-out-strong) last:pb-0 starting:-translate-y-2 starting:opacity-0 motion-reduce:transition-opacity"
        >
            <span aria-hidden="true" class=LINE></span>
            <span class=DOT>
                <Show
                    when=move || is_public
                    fallback=move || {
                        view! {
                            <LockIcon />
                        }
                    }
                >
                    <MegaphoneIcon />
                </Show>
            </span>
            <div class="flex min-w-0 flex-1 flex-col gap-1">
                <div class="flex min-h-6 flex-wrap items-center gap-2">
                    <span class="text-[13px] font-medium">{author}</span>
                    <span class="text-muted-foreground text-xs tabular-nums">
                        {clock_of(entry.minute)}
                    </span>
                    <Show when=move || has_stage>
                        <Badge variant=stage.variant()>{stage.name()}</Badge>
                    </Show>
                    <span class="sr-only">
                        <Show
                            when=move || is_public
                            fallback=move || {
                                view! {
                                    "Team note"
                                }
                            }
                        >
                            "Public update"
                        </Show>
                    </span>
                </div>
                <p class="text-muted-foreground text-[13px] text-pretty wrap-break-word">
                    {entry.text}
                </p>
            </div>
        </li>
    }
}

#[component]
pub fn Trace05() -> impl IntoView {
    let incident = RwSignal::new(Incident::new());
    let submit = move |event: ev::SubmitEvent| {
        event.prevent_default();
        incident.write().post();
    };
    let choose_stage = move |next: Option<String>| {
        let stage = next.and_then(|next| stage_named(&next));
        if let Some(stage) = stage {
            incident.write().stage = stage;
        }
    };
    view! {
        <section aria-label="Incident" class=cn(&[CARD, "max-w-xl"])>
            <header class="hairline-b border-border flex flex-col gap-2 p-4">
                <div class="flex items-center justify-between gap-2">
                    <For each=move || [incident.read().stage_now()] key=|stage| *stage let:stage>
                        <Badge variant=stage.variant()>{stage.name()}</Badge>
                    </For>
                    <p role="status" class="text-muted-foreground text-xs tabular-nums">
                        {move || incident.read().duration_text()}
                    </p>
                </div>
                <h3 class="text-base font-semibold text-balance">
                    "Orders refused on the online shop"
                </h3>
                <Segments
                    label="Entries"
                    class="w-fit"
                    value=Signal::derive(move || segment_of(incident.read().only_public))
                    segments=segments()
                    on_value_change=move |next: String| incident.write().only_public = next == "public"
                />
            </header>
            <ol aria-label="Entries" class="flex flex-col p-4">
                <For each=move || incident.read().shown() key=|entry| entry.id let:entry>
                    <EntryView entry=entry />
                </For>
            </ol>
            <form
                class="hairline-t border-border bg-foreground/[0.02] flex flex-col gap-3 p-4"
                on:submit=submit
            >
                <Textarea
                    attr:aria-label="What happened?"
                    attr:placeholder="What happened?"
                    class="min-h-16"
                    value=Signal::derive(move || incident.read().draft.clone())
                    on_value_change=move |next: String| incident.write().draft = next
                />
                <div class="flex flex-wrap items-center gap-3">
                    <Select
                        value=Signal::derive(move || Some(incident.read().stage.name().to_string()))
                        on_value_change=choose_stage
                    >
                        <SelectTrigger
                            size=ControlSize::Sm
                            class="w-40"
                            attr:aria-label="Stage after this note"
                        >
                            <SelectValue />
                        </SelectTrigger>
                        <SelectContent>
                            <For each=move || STAGES key=|stage| *stage let:stage>
                                <SelectItem value=stage.name()>{stage.name()}</SelectItem>
                            </For>
                        </SelectContent>
                    </Select>
                    <label class="flex cursor-pointer items-center gap-2 text-xs">
                        <Switch
                            checked=Signal::derive(move || incident.read().is_public)
                            on_checked_change=move |next: bool| incident.write().is_public = next
                        />
                        "Public"
                    </label>
                    <Button
                        r#type="submit"
                        size=ButtonSize::Sm
                        class="ml-auto"
                        disabled=Signal::derive(move || !incident.read().can_post())
                    >
                        "Add to the timeline"
                    </Button>
                </div>
            </form>
        </section>
    }
}
