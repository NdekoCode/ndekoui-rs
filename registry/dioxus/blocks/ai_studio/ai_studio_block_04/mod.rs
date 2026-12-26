pub mod data;
pub mod panel;
pub mod search_test;

use dioxus::prelude::*;

use ndekoui_dioxus::cn;
use ndekoui_dioxus::icons::{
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
    on_use: EventHandler<bool>,
    on_read: EventHandler<()>,
    on_remove: EventHandler<()>,
) -> Element {
    let is_reading = source.state == State::Reading;
    let is_ready = source.state == State::Ready;
    rsx! {
        li { class: cn(&[WELL, ENTER, ROW]),
            span { "aria-hidden": "true", class: "text-muted-foreground [&_svg]:size-4",
                if is_website(&source) {
                    GlobeIcon {}
                } else {
                    FileTextIcon {}
                }
            }
            div { class: "min-w-0",
                p { class: "truncate text-[13px] font-medium", "{source.name}" }
                p { class: cn(&[HINT, "tabular-nums"]), {line_of(&source)} }
            }
            Switch {
                checked: source.is_used,
                disabled: !is_ready,
                aria_label: "Use {source.name}",
                on_checked_change: on_use,
            }
            div { class: "col-span-2 col-start-2 flex flex-wrap items-center gap-1",
                Badge { variant: state_variant_of(source.state), class: "me-auto", {state_label_of(source.state)} }
                div { class: "ms-auto flex items-center gap-1",
                    Button {
                        size: ButtonSize::Sm,
                        variant: ButtonVariant::Ghost,
                        disabled: is_reading,
                        onclick: move |_| on_read.call(()),
                        RefreshCwIcon { class: spin_class_of(is_reading) }
                        {refresh_label_of(source.state)}
                    }
                    Button {
                        size: ButtonSize::IconSm,
                        variant: ButtonVariant::Ghost,
                        aria_label: "Remove {source.name}",
                        onclick: move |_| on_remove.call(()),
                        Trash2Icon {}
                    }
                }
            }
        }
    }
}

#[component]
pub fn AiStudioBlock04() -> Element {
    let mut sources = use_signal(starting_sources);
    let mut address = use_signal(String::new);
    let mut problem = use_signal(|| None::<&'static str>);
    let mut removed = use_signal(|| None::<(usize, Source)>);
    let mut is_reading = use_signal(|| false);
    let current = sources();
    let has_problem = problem().is_some();

    use_delay(is_reading, READ_MS, move || {
        let next = sources.peek().iter().map(finished).collect::<Vec<Source>>();
        sources.set(next);
        is_reading.set(false);
    });
    let add = move |event: FormEvent| {
        event.prevent_default();
        let name = clean_address(&address.peek());
        let found = problem_with(&name, &sources.peek());
        problem.set(found);
        if found.is_some() {
            return;
        }
        let after_removed = removed
            .peek()
            .as_ref()
            .map_or(0, |(_, source)| source.id + 1);
        let id = next_id_of(&sources.peek()).max(after_removed);
        sources.write().insert(0, new_source(id, &name));
        address.set(String::new());
        is_reading.set(true);
    };
    let bring_back = move |_| {
        let last = removed.write().take();
        if let Some((place, source)) = last {
            let place = place.min(sources.peek().len());
            let is_unread = source.state == State::Reading;
            sources.write().insert(place, source);
            if is_unread {
                is_reading.set(true);
            }
        }
    };

    rsx! {
        div { class: "bg-background text-foreground @container min-h-dvh w-full",
            div { class: "mx-auto flex max-w-6xl flex-col gap-5 p-4 @3xl:p-6",
                header { class: "flex flex-col gap-0.5",
                    h1 { class: "text-lg font-semibold", "What the assistant knows" }
                    p { class: "text-muted-foreground text-[13px]", "Fjord Bikes. Add a source, switch it on, then ask a question to see what it finds." }
                }
                div { class: "grid gap-4 @4xl:grid-cols-[minmax(0,1fr)_22rem] @4xl:items-start",
                    PanelCard {
                        title: "Sources",
                        hint: summary_of(&current),
                        note: "Fictional sources. No address is visited.",
                        action: rsx! {
                            if removed.read().is_some() {
                                Button { size: ButtonSize::Sm, variant: ButtonVariant::Ghost, onclick: bring_back,
                                    UndoIcon {}
                                    "Bring back the last one"
                                }
                            }
                        },
                        form { class: "flex flex-col gap-1.5", onsubmit: add,
                            div { class: "flex gap-1.5",
                                Input {
                                    value: address(),
                                    aria_label: "Address of a website",
                                    aria_invalid: "{has_problem}",
                                    placeholder: "blog.fjordbikes.example",
                                    on_value_change: move |next: String| {
                                        address.set(next);
                                        problem.set(None);
                                    },
                                }
                                Button { r#type: "submit", variant: ButtonVariant::Outline,
                                    PlusIcon {}
                                    "Add website"
                                }
                            }
                            if let Some(problem) = problem() {
                                p { role: "alert", class: "text-destructive-ink text-xs", "{problem}" }
                            }
                        }
                        if current.is_empty() {
                            p { class: "text-muted-foreground py-12 text-center text-[13px]", "No source yet. The assistant only knows what you add here." }
                        }
                        ul { class: "flex flex-col gap-1.5",
                            for (place, source) in current.iter().cloned().enumerate() {
                                SourceRow {
                                    key: "{source.id}",
                                    source: source.clone(),
                                    on_use: move |is_used: bool| {
                                        let next = with_source(&sources.peek(), source.id, |found| found.is_used = is_used);
                                        sources.set(next);
                                    },
                                    on_read: move |_| {
                                        let next = with_source(&sources.peek(), source.id, |found| found.state = State::Reading);
                                        sources.set(next);
                                        is_reading.set(true);
                                    },
                                    on_remove: move |_| {
                                        let gone = sources.write().remove(place);
                                        removed.set(Some((place, gone)));
                                    },
                                }
                            }
                        }
                    }
                    SearchTest { sources: current.clone() }
                }
            }
        }
    }
}
