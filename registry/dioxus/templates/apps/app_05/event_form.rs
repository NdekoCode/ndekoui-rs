use dioxus::prelude::*;
use ndekoui_dioxus::cn;
use ndekoui_dioxus::icons::{ChevronLeftIcon, ChevronRightIcon};

use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::components::ui::dialog::{
    Dialog, DialogContent, DialogDescription, DialogHeader, DialogTitle,
};
use crate::components::ui::input::Input;

use super::data::CALENDARS;
use super::dates::long_date_of;
use super::dom::hold_typing;
use super::model::Draft;
use super::store::{Store, act};
use super::time_grid::calendar_dot_of;

const LABEL: &str = "text-[13px] font-medium";

const CHOICE: &str = "bg-foreground/[0.04] hover:bg-foreground/[0.07] has-checked:bg-primary/10 has-checked:text-primary-ink has-focus-visible:ring-ring/40 flex h-8 cursor-pointer items-center gap-2 rounded-md px-2.5 text-[13px] transition-colors duration-150 has-focus-visible:ring-[3px]";

fn heading_of(draft: &Draft) -> &'static str {
    match draft.id {
        Some(_) => "Edit event",
        None => "New event",
    }
}

#[component]
fn Problem(text: Option<&'static str>) -> Element {
    rsx! {
        if let Some(text) = text {
            p { role: "alert", class: "text-destructive-ink text-xs", "{text}" }
        }
    }
}

#[component]
fn DayField(store: Store, day: i32) -> Element {
    let step = move |by: i32| {
        act(store, |agenda| agenda.change_draft(|draft| draft.day += by));
    };
    rsx! {
        div { role: "group", aria_label: "Day", class: "flex flex-col gap-1.5",
            span { class: LABEL, "Day" }
            div { class: "bg-foreground/[0.04] flex h-9 items-center justify-between rounded-md px-0.5",
                Button {
                    r#type: "button",
                    variant: ButtonVariant::Ghost,
                    size: ButtonSize::IconSm,
                    aria_label: "One day earlier",
                    onclick: move |_| step(-1),
                    ChevronLeftIcon {}
                }
                span { aria_live: "polite", class: "truncate text-[13px] tabular-nums", {long_date_of(day)} }
                Button {
                    r#type: "button",
                    variant: ButtonVariant::Ghost,
                    size: ButtonSize::IconSm,
                    aria_label: "One day later",
                    onclick: move |_| step(1),
                    ChevronRightIcon {}
                }
            }
        }
    }
}

#[component]
fn CalendarField(store: Store, chosen: usize) -> Element {
    let choose = move |index: usize| {
        act(store, |agenda| {
            agenda.change_draft(|draft| draft.calendar = index)
        });
    };
    rsx! {
        fieldset { class: "flex flex-col gap-1.5",
            legend { class: cn(&[LABEL, "mb-1.5"]), "Calendar" }
            div { class: "flex flex-wrap gap-1.5",
                for (index, calendar) in CALENDARS.iter().enumerate() {
                    label { key: "{calendar.name}", class: CHOICE,
                        input {
                            r#type: "radio",
                            name: "event-calendar",
                            class: "sr-only",
                            checked: index == chosen,
                            onchange: move |_| choose(index),
                        }
                        span { "aria-hidden": "true", class: "size-2 rounded-full", style: calendar_dot_of(index) }
                        "{calendar.name}"
                    }
                }
            }
        }
    }
}

#[component]
fn Fields(store: Store, draft: Draft) -> Element {
    let title_problem = draft.title_problem().filter(|_| draft.has_tried);
    let time_problem = draft.time_problem().filter(|_| draft.has_tried);
    let submit = move |event: FormEvent| {
        event.prevent_default();
        act(store, |agenda| {
            agenda.save();
        });
    };
    let write = move |change: fn(&mut Draft, String), text: String| {
        act(store, |agenda| {
            agenda.change_draft(|draft| change(draft, text))
        });
    };
    rsx! {
        form {
            novalidate: true,
            class: "flex flex-col gap-4",
            onsubmit: submit,
            onkeydown: move |event| hold_typing(&event),
            label { class: "flex flex-col gap-1.5",
                span { class: LABEL, "Title" }
                Input {
                    "data-event-title": "true",
                    aria_invalid: "{title_problem.is_some()}",
                    placeholder: "What is happening?",
                    value: draft.title.clone(),
                    on_value_change: move |text: String| write(|draft, text| draft.title = text, text),
                }
                Problem { text: title_problem }
            }
            DayField { store, day: draft.day }
            div { class: "flex flex-col gap-1.5",
                div { class: "grid grid-cols-2 gap-3",
                    label { class: "flex flex-col gap-1.5",
                        span { class: LABEL, "Starts" }
                        Input {
                            r#type: "time",
                            step: "900",
                            aria_invalid: "{time_problem.is_some()}",
                            value: draft.start.clone(),
                            on_value_change: move |text: String| write(|draft, text| draft.start = text, text),
                        }
                    }
                    label { class: "flex flex-col gap-1.5",
                        span { class: LABEL, "Ends" }
                        Input {
                            r#type: "time",
                            step: "900",
                            aria_invalid: "{time_problem.is_some()}",
                            value: draft.end.clone(),
                            on_value_change: move |text: String| write(|draft, text| draft.end = text, text),
                        }
                    }
                }
                Problem { text: time_problem }
            }
            label { class: "flex flex-col gap-1.5",
                span { class: LABEL, "Place" }
                Input {
                    placeholder: "Room, address or call",
                    value: draft.place.clone(),
                    on_value_change: move |text: String| write(|draft, text| draft.place = text, text),
                }
            }
            CalendarField { store, chosen: draft.calendar }
            div { class: "flex justify-end gap-2 pt-1",
                Button {
                    r#type: "button",
                    variant: ButtonVariant::Ghost,
                    onclick: move |_| act(store, |agenda| agenda.is_writing = false),
                    "Cancel"
                }
                Button { r#type: "submit", "Save event" }
            }
        }
    }
}

#[component]
pub fn EventForm(store: Store) -> Element {
    let is_open = store.read().is_writing;
    let Some(draft) = store.read().draft.clone() else {
        return rsx! {};
    };
    rsx! {
        Dialog {
            open: is_open,
            on_open_change: move |is_open: bool| act(store, |agenda| agenda.is_writing = is_open),
            DialogContent { class: "sm:max-w-md",
                div { class: "flex flex-col gap-5",
                    DialogHeader {
                        DialogTitle { {heading_of(&draft)} }
                        DialogDescription { "The day runs from 07:00 to 21:00." }
                    }
                    Fields { store, draft }
                }
            }
        }
    }
}
