use dioxus::prelude::*;
use ndekoui_dioxus::cn;
use ndekoui_dioxus::icons::{BellIcon, CheckIcon, CircleCheckIcon};
use ndekoui_dioxus::toast::{self, ToastOptions};

use crate::components::auth_kit_43::parts::account_kit::{
    AccountPanel, ENTER, PANEL_FOOT, ROW, RowText,
};
use crate::components::words::count_of;
use crate::components::avatar::Avatar;
use crate::components::button::{Button, ButtonSize, ButtonVariant};
use crate::components::chat_motion::Fold;
use crate::components::progress::Progress;
use crate::components::segments::{Segment, Segments};
use crate::components::switch::Switch;

const MEMBERS: usize = 14;

const FIRST_GRACE: &str = "14";

#[derive(Clone, Copy, PartialEq, Eq)]
struct Person {
    name: &'static str,
    line: &'static str,
}

const MISSING: [Person; 4] = [
    Person {
        name: "Oskar Lindqvist-Moreau",
        line: "Admin, signs in with a password only",
    },
    Person {
        name: "Tomas Reyle",
        line: "Viewer, signs in with a password only",
    },
    Person {
        name: "Amara Dunfield",
        line: "Member, started the set-up and did not finish",
    },
    Person {
        name: "Juno Hask",
        line: "Viewer, has not signed in yet",
    },
];

type Reminded = [bool; MISSING.len()];

fn grace_segments() -> Vec<Segment> {
    vec![
        Segment::new("7", "7 days"),
        Segment::new(FIRST_GRACE, "14 days"),
        Segment::new("30", "30 days"),
    ]
}

fn protected_count() -> usize {
    MEMBERS - MISSING.len()
}

fn reminded_count_of(reminded: &Reminded) -> usize {
    reminded.iter().filter(|is_reminded| **is_reminded).count()
}

fn consequence_of(is_required: bool, grace: &str) -> String {
    if is_required {
        return format!("Without it after {grace} days, a member can only open the set-up screen");
    }
    "Members choose for themselves, nobody is blocked".to_string()
}

fn remind_line_of(waiting: usize) -> String {
    if waiting == 0 {
        return "Everyone here has been reminded".to_string();
    }
    count_of(waiting, "person to remind", Some("people to remind"))
}

#[component]
fn MissingRow(person: Person, is_reminded: bool, on_remind: EventHandler<()>) -> Element {
    rsx! {
        li { class: ROW,
            Avatar { seed: person.name, class: "size-8 shrink-0" }
            RowText { title: person.name, line: person.line }
            if is_reminded {
                span { role: "status", class: cn(&["text-success-foreground flex h-7 items-center gap-1.5 text-xs", ENTER]),
                    CheckIcon { class: "size-3.5" }
                    "Reminded"
                }
            } else {
                Button {
                    variant: ButtonVariant::Outline,
                    size: ButtonSize::Sm,
                    class: "rounded-md",
                    aria_label: "Remind {person.name}",
                    onclick: move |_| on_remind.call(()),
                    "Remind"
                }
            }
        }
    }
}

#[component]
pub fn AuthKit43() -> Element {
    let mut is_required = use_signal(|| true);
    let mut grace = use_signal(|| FIRST_GRACE.to_string());
    let mut reminded = use_signal(|| [false; MISSING.len()]);
    let current = reminded();
    let waiting = MISSING.len() - reminded_count_of(&current);
    let protected = protected_count();
    let remind_all = move |_: MouseEvent| {
        reminded.set([true; MISSING.len()]);
        toast::success("Reminders sent", ToastOptions::new());
    };

    rsx! {
        AccountPanel {
            class: "max-w-xl",
            title: "Two-factor sign in",
            line: "A code or a passkey on top of the password, for all of Fernhollow",
            action: rsx! {
                Switch {
                    aria_label: "Require two-factor sign in",
                    checked: is_required(),
                    on_checked_change: move |is_on: bool| is_required.set(is_on),
                }
            },
            div { class: "flex flex-col px-4 pb-4 sm:px-5",
                p { "aria-live": "polite", class: "text-muted-foreground text-pretty",
                    {consequence_of(is_required(), &grace.read())}
                }
                Fold { open: is_required(),
                    div { class: "flex flex-wrap items-center justify-between gap-2 pt-3",
                        span { class: "font-medium", "Time to set it up" }
                        Segments {
                            value: grace(),
                            segments: grace_segments(),
                            label: "Time to set it up",
                            on_value_change: move |days: String| grace.set(days),
                        }
                    }
                }
            }
            div { class: "bg-foreground/[0.03] mx-4 mb-3 flex flex-col gap-2.5 rounded-lg p-3 sm:mx-5",
                p { class: "flex items-center gap-2",
                    CircleCheckIcon { class: "text-success-foreground size-4 shrink-0" }
                    span { class: "tabular-nums", "{protected} of {MEMBERS} members are set up" }
                }
                Progress {
                    aria_label: "Members with two-factor sign in",
                    value: protected as f64,
                    max: MEMBERS as f64,
                }
            }
            h3 { class: "text-muted-foreground px-4 pt-1 text-xs font-medium sm:px-5", "Still missing it" }
            ul { class: "hairline-divide-y divide-border flex flex-col",
                for (index, person) in MISSING.into_iter().enumerate() {
                    MissingRow {
                        key: "{person.name}",
                        person,
                        is_reminded: current[index],
                        on_remind: move |_: ()| reminded.write()[index] = true,
                    }
                }
            }
            div { class: PANEL_FOOT,
                span { "aria-live": "polite", class: "tabular-nums", {remind_line_of(waiting)} }
                Button { variant: ButtonVariant::Secondary, size: ButtonSize::Sm, class: "rounded-md", disabled: waiting == 0, onclick: remind_all,
                    BellIcon { class: "size-3.5" }
                    "Remind everyone"
                }
            }
        }
    }
}

/// The parts this component shares with others of its category.
pub mod parts;
