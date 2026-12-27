use dioxus::prelude::*;
use ndekoui_dioxus::icons::{ArchiveIcon, LogOutIcon, PlusIcon};

use crate::components::ui::avatar::Avatar;
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::components::ui::checkbox::Checkbox;
use crate::components::ui::empty_state::EmptyState;
use crate::components::ui::input::Input;

use super::data::{CHORES, PRODUCT_NAME, Step, first_name_of};
use super::parts::{BrandLine, StepTitle, focus_title};
use super::session::Session;

const DONE_TEXT: &str = "text-muted-foreground min-w-0 flex-1 truncate text-[13px] line-through transition-colors duration-150";

const OPEN_TEXT: &str =
    "text-foreground min-w-0 flex-1 truncate text-[13px] transition-colors duration-150";

#[derive(Clone, PartialEq, Eq)]
struct Chore {
    id: usize,
    label: String,
    owner: String,
    is_done: bool,
}

fn first_chores() -> Vec<Chore> {
    let chores = CHORES.iter().enumerate().map(|(id, (label, owner))| Chore {
        id,
        label: label.to_string(),
        owner: owner.to_string(),
        is_done: false,
    });
    chores.collect()
}

fn text_class_of(is_done: bool) -> &'static str {
    if is_done {
        return DONE_TEXT;
    }
    OPEN_TEXT
}

fn left_line_of(chores: &[Chore]) -> String {
    let left = chores.iter().filter(|chore| !chore.is_done).count();
    match left {
        0 => "Everything is done.".to_string(),
        1 => "1 thing left for the house.".to_string(),
        _ => format!("{left} things left for the house."),
    }
}

#[component]
pub fn HomeScreen(session: Session) -> Element {
    let mut chores = use_signal(first_chores);
    let mut next_id = use_signal(|| CHORES.len());
    let mut draft = use_signal(String::new);

    let first_name = first_name_of(&session.name.read());
    let owner = session.name.cloned();
    let done_count = chores.read().iter().filter(|chore| chore.is_done).count();
    let left_line = left_line_of(&chores.read());
    let is_empty = chores.read().is_empty();
    let is_draft_empty = draft.read().trim().is_empty();

    let add = move |event: FormEvent| {
        event.prevent_default();
        let label = draft.peek().trim().to_string();
        if label.is_empty() {
            return;
        }
        let id = *next_id.peek();
        let chore = Chore {
            id,
            label,
            owner: "You".to_string(),
            is_done: false,
        };
        chores.write().push(chore);
        next_id += 1;
        draft.set(String::new());
    };

    let clear_done = move |_| {
        chores.write().retain(|chore| !chore.is_done);
        focus_title();
    };

    let mut toggle = move |id: usize| {
        let mut list = chores.write();
        let found = list.iter_mut().find(|chore| chore.id == id);
        if let Some(chore) = found {
            chore.is_done = !chore.is_done;
        }
    };

    rsx! {
        div {
            "data-auth-page": "true",
            class: "bg-sidebar text-foreground flex min-h-dvh w-full flex-col gap-10 px-4 py-6 sm:px-8",
            header { class: "mx-auto flex w-full max-w-2xl items-center justify-between gap-4",
                BrandLine { name: PRODUCT_NAME,
                    ArchiveIcon { class: "size-4" }
                }
                div { class: "flex items-center gap-2",
                    Avatar { seed: owner }
                    Button {
                        variant: ButtonVariant::Ghost,
                        onclick: move |_| session.go_to(Step::SignIn),
                        LogOutIcon {}
                        "Sign out"
                    }
                }
            }
            main { class: "mx-auto flex w-full max-w-2xl flex-col gap-6",
                StepTitle { title: "Good evening, {first_name}", takes_focus: true, "{left_line}" }
                section { aria_label: "House list", class: "bg-card hairline-ring ring-border rounded-xl p-2",
                    form { onsubmit: add, class: "flex items-center gap-2 p-1.5",
                        Input {
                            aria_label: "Add something to the list",
                            placeholder: "Add something for the house",
                            value: draft(),
                            on_value_change: move |next: String| draft.set(next),
                            class: "min-w-0 flex-1",
                        }
                        Button {
                            r#type: "submit",
                            size: ButtonSize::Lg,
                            disabled: is_draft_empty,
                            PlusIcon {}
                            "Add"
                        }
                    }
                    if is_empty {
                        EmptyState {
                            title: "Nothing on the list",
                            description: "Add the first thing the house needs.",
                        }
                    }
                    ul {
                        for chore in chores() {
                            li { key: "{chore.id}",
                                label { class: "hover:bg-foreground/[0.03] flex cursor-pointer items-center gap-3 rounded-lg px-2.5 py-2.5 transition-colors duration-150",
                                    Checkbox {
                                        checked: chore.is_done,
                                        on_checked_change: move |_| toggle(chore.id),
                                    }
                                    span { class: text_class_of(chore.is_done), "{chore.label}" }
                                    span { class: "text-muted-foreground shrink-0 text-xs", "{chore.owner}" }
                                }
                            }
                        }
                    }
                }
                if done_count > 0 {
                    Button {
                        variant: ButtonVariant::Outline,
                        class: "w-fit",
                        onclick: clear_done,
                        "Clear finished"
                    }
                }
            }
        }
    }
}
