pub mod data;
pub mod panel;
pub mod search_test;

use leptos::ev;
use leptos::prelude::*;

use ndekoui_leptos::cn;
use ndekoui_leptos::icons::{
    FileTextIcon, GlobeIcon, PlusIcon, RefreshCwIcon, Trash2Icon, UndoIcon,
};

use crate::components::lib::words::count_of;
use crate::components::ui::badge::{Badge, BadgeVariant};
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::components::ui::input::Input;
use crate::components::ui::switch::Switch;

use self::data::{
    Source, State, clean_address, finished, new_source, next_id_of, problem_with, starting_sources,
    total_of,
};
use self::panel::{ENTER, HINT, PanelCard, WELL, use_delay};
use self::search_test::SearchTest;

const READ_MS: u64 = 1_800;

const ROW: &str = "grid grid-cols-[1.25rem_minmax(0,1fr)_auto] items-center gap-x-3 gap-y-2 p-3";

fn state_label_of(state: State) -> &'static str {
    match state {
        State::Ready => "Ready",
        State::Reading => "Reading",
        State::Failed => "Asks for a password",
    }
}

fn state_variant_of(state: State) -> BadgeVariant {
    match state {
        State::Ready => BadgeVariant::Success,
        State::Reading => BadgeVariant::Info,
        State::Failed => BadgeVariant::Destructive,
    }
}

fn line_of(source: &Source) -> String {
    let passages = count_of(source.passages, "passage", None);
    format!("{}, {passages}. {}", source.kind, source.age)
}

fn summary_of(sources: &[Source]) -> String {
    let used = sources.iter().filter(|source| source.is_used).count();
    let names = count_of(used, "source", None);
    let passages = count_of(total_of(sources), "passage", None);
    format!("{names} in use, {passages}")
}

fn refresh_label_of(state: State) -> &'static str {
    if state == State::Failed {
        return "Try again";
    }
    "Read again"
}

fn spin_class_of(is_reading: bool) -> &'static str {
    if is_reading {
        return "animate-spin motion-reduce:animate-none";
    }
    ""
}

fn is_website(source: &Source) -> bool {
    source.kind == "Website"
}

fn with_source(sources: &[Source], id: usize, edit: impl Fn(&mut Source)) -> Vec<Source> {
    let mut next = sources.to_vec();
    for source in next.iter_mut() {
        if source.id == id {
            edit(source);
        }
    }
    next
}

#[component]
fn SourceRow(
    source: Source,
    sources: RwSignal<Vec<Source>>,
    removed: RwSignal<Option<(usize, Source)>>,
    is_reading: RwSignal<bool>,
) -> impl IntoView {
    let id = source.id;
    let name = source.name.clone();
    let shows_globe = is_website(&source);
    let current = Memo::new(move |_| {
        let found = sources.with(|entries| entries.iter().find(|entry| entry.id == id).cloned());
        found.unwrap_or_else(|| source.clone())
    });
    let state = move || current.get().state;
    let is_used = Signal::derive(move || current.get().is_used);
    let is_not_ready = Signal::derive(move || state() != State::Ready);
    let is_busy = Signal::derive(move || state() == State::Reading);
    let variant = Signal::derive(move || state_variant_of(state()));
    let spin_class = Signal::derive(move || spin_class_of(is_busy.get()).to_string());
    let change_use = move |next_used: bool| {
        let next = sources
            .with_untracked(|entries| with_source(entries, id, |found| found.is_used = next_used));
        sources.set(next);
    };
    let read = move |_: ev::MouseEvent| {
        let next = sources.with_untracked(|entries| {
            with_source(entries, id, |found| found.state = State::Reading)
        });
        sources.set(next);
        is_reading.set(true);
    };
    let remove = move |_: ev::MouseEvent| {
        let place =
            sources.with_untracked(|entries| entries.iter().position(|entry| entry.id == id));
        let Some(place) = place else {
            return;
        };
        let gone = current.get_untracked();
        sources.update(|entries| entries.retain(|entry| entry.id != id));
        removed.set(Some((place, gone)));
    };
    view! {
        <li class=cn(&[WELL, ENTER, ROW])>
            <span aria-hidden="true" class="text-muted-foreground [&_svg]:size-4">
                <Show when=move || shows_globe fallback=|| view! { <FileTextIcon /> }>
                    <GlobeIcon />
                </Show>
            </span>
            <div class="min-w-0">
                <p class="truncate text-[13px] font-medium">{name.clone()}</p>
                <p class=cn(
                    &[HINT, "tabular-nums"],
                )>{move || current.with(line_of)}</p>
            </div>
            <Switch
                checked=is_used
                disabled=is_not_ready
                attr:aria-label=format!("Use {name}")
                on_checked_change=change_use
            />
            <div class="col-span-2 col-start-2 flex flex-wrap items-center gap-1">
                <Badge variant=variant class="me-auto">
                    {move || state_label_of(state())}
                </Badge>
                <div class="ms-auto flex items-center gap-1">
                    <Button
                        size=ButtonSize::Sm
                        variant=ButtonVariant::Ghost
                        disabled=is_busy
                        on_click=read
                    >
                        <RefreshCwIcon class=spin_class />
                        {move || refresh_label_of(state())}
                    </Button>
                    <Button
                        size=ButtonSize::IconSm
                        variant=ButtonVariant::Ghost
                        attr:aria-label=format!("Remove {name}")
                        on_click=remove
                    >
                        <Trash2Icon />
                    </Button>
                </div>
            </div>
        </li>
    }
}

#[component]
pub fn AiStudioBlock04() -> impl IntoView {
    let sources = RwSignal::new(starting_sources());
    let address = RwSignal::new(String::new());
    let problem = RwSignal::new(None::<&'static str>);
    let removed = RwSignal::new(None::<(usize, Source)>);
    let is_reading = RwSignal::new(false);
    let summary = Signal::derive(move || Some(sources.with(|current| summary_of(current))));

    use_delay(is_reading, READ_MS, move || {
        let next = sources.with_untracked(|current| {
            let entries = current.iter().map(finished);
            entries.collect::<Vec<Source>>()
        });
        sources.set(next);
        is_reading.set(false);
    });
    let change_address = move |next: String| {
        address.set(next);
        problem.set(None);
    };
    let add = move |event: ev::SubmitEvent| {
        event.prevent_default();
        let name = address.with_untracked(|text| clean_address(text));
        let found = sources.with_untracked(|current| problem_with(&name, current));
        problem.set(found);
        if found.is_some() {
            return;
        }
        let after_removed =
            removed.with_untracked(|last| last.as_ref().map_or(0, |(_, source)| source.id + 1));
        let next_id = sources.with_untracked(|current| next_id_of(current));
        let id = next_id.max(after_removed);
        sources.update(|current| current.insert(0, new_source(id, &name)));
        address.set(String::new());
        is_reading.set(true);
    };
    let bring_back = move |_: ev::MouseEvent| {
        let last = removed.try_update(Option::take).flatten();
        if let Some((place, source)) = last {
            let place = place.min(sources.with_untracked(Vec::len));
            let is_unread = source.state == State::Reading;
            sources.update(|current| current.insert(place, source));
            if is_unread {
                is_reading.set(true);
            }
        }
    };
    let problem_line = move || {
        let text = problem.get()?;
        Some(view! {
            <p role="alert" class="text-destructive-ink text-xs">
                {text}
            </p>
        })
    };

    view! {
        <div class="bg-background text-foreground @container min-h-dvh w-full">
            <div class="mx-auto flex max-w-6xl flex-col gap-5 p-4 @3xl:p-6">
                <header class="flex flex-col gap-0.5">
                    <h1 class="text-lg font-semibold">"What the assistant knows"</h1>
                    <p class="text-muted-foreground text-[13px]">
                        "Fjord Bikes. Add a source, switch it on, then ask a question to see what it finds."
                    </p>
                </header>
                <div class="grid gap-4 @4xl:grid-cols-[minmax(0,1fr)_22rem] @4xl:items-start">
                    <PanelCard
                        title="Sources"
                        hint=summary
                        note="Fictional sources. No address is visited."
                        action=move || {
                            view! {
                                <Show when=move || removed.with(Option::is_some)>
                                    <Button
                                        size=ButtonSize::Sm
                                        variant=ButtonVariant::Ghost
                                        on_click=bring_back
                                    >
                                        <UndoIcon />
                                        "Bring back the last one"
                                    </Button>
                                </Show>
                            }
                        }
                    >
                        <form class="flex flex-col gap-1.5" on:submit=add>
                            <div class="flex gap-1.5">
                                <Input
                                    value=address
                                    attr:aria-label="Address of a website"
                                    attr:aria-invalid=move || {
                                        problem.get().is_some().to_string()
                                    }
                                    attr:placeholder="blog.fjordbikes.example"
                                    on_value_change=change_address
                                />
                                <Button r#type="submit" variant=ButtonVariant::Outline>
                                    <PlusIcon />
                                    "Add website"
                                </Button>
                            </div>
                            {problem_line}
                        </form>
                        <Show when=move || sources.with(Vec::is_empty)>
                            <p class="text-muted-foreground py-12 text-center text-[13px]">
                                "No source yet. The assistant only knows what you add here."
                            </p>
                        </Show>
                        <ul class="flex flex-col gap-1.5">
                            <For each=move || sources.get() key=|source| source.id let:source>
                                <SourceRow
                                    source=source
                                    sources=sources
                                    removed=removed
                                    is_reading=is_reading
                                />
                            </For>
                        </ul>
                    </PanelCard>
                    <SearchTest sources=sources />
                </div>
            </div>
        </div>
    }
}
