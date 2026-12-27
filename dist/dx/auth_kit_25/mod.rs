use dioxus::prelude::*;
use ndekoui_dioxus::cn;
use ndekoui_dioxus::effect::{on_cleanup, start_timeout, use_cleanup_effect};
use ndekoui_dioxus::icons::{
    CheckIcon, ChevronsUpDownIcon, HomeIcon, ImagePlusIcon, InboxIcon, LoaderCircleIcon,
    SettingsIcon, UsersIcon, XIcon,
};
use ndekoui_dioxus::toast::{self, ToastOptions};

use crate::components::auth_kit_25::parts::account_kit::{ENTER, slug_of};
use crate::components::auth_kit_25::parts::account_picture::{PicturePicker, PictureShape};
use crate::components::use_timeouts::use_timeouts;
use crate::components::auth_card::{ErrorPresence, SubmitButton};
use crate::components::button::{Button, ButtonSize, ButtonVariant};
use crate::components::chat_motion::Swap;
use crate::components::company_mark::CompanyMark;
use crate::components::drawn_check::{DrawnCheck, DrawnCheckTone};
use crate::components::field::{Field, FieldLabel};
use crate::components::input::Input;

const CHECK_MS: u64 = 600;

const CREATE_MS: u64 = 1200;

const MIN_SLUG: usize = 3;

const TAKEN_SLUGS: [&str; 3] = ["fernhollow", "tarn-and-ash", "studio"];

const SHELL: &str = "bg-card hairline-ring ring-border grid w-full min-w-0 max-w-3xl overflow-hidden rounded-2xl p-1.5 text-[13px] shadow-[0_1px_2px_rgb(0_0_0/0.04)] sm:grid-cols-[minmax(0,1fr)_15rem]";

const STAGE: &str = "bg-foreground/[0.03] hidden flex-col gap-4 rounded-[calc(var(--radius-2xl)-0.375rem)] p-4 sm:flex";

const SKETCH_LINE: &str = "bg-foreground/[0.07] h-2 rounded-full";

#[derive(Clone, Copy, PartialEq, Eq)]
enum SlugCheck {
    Empty,
    Short,
    Checking,
    Free,
    Taken,
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Phase {
    Editing,
    Creating,
    Created,
}

fn check_of(slug: &str, checked: &str) -> SlugCheck {
    if slug.is_empty() {
        return SlugCheck::Empty;
    }
    if slug.len() < MIN_SLUG {
        return SlugCheck::Short;
    }
    if slug != checked {
        return SlugCheck::Checking;
    }
    if TAKEN_SLUGS.contains(&slug) {
        return SlugCheck::Taken;
    }
    SlugCheck::Free
}

fn check_line_of(check: SlugCheck, slug: &str) -> String {
    match check {
        SlugCheck::Empty => "Lowercase letters, numbers and dashes".to_string(),
        SlugCheck::Short => format!("Use at least {MIN_SLUG} characters"),
        SlugCheck::Checking => "Checking this address".to_string(),
        SlugCheck::Free => format!("{slug} is free"),
        SlugCheck::Taken => format!("{slug} is already used"),
    }
}

fn check_tone_of(check: SlugCheck) -> &'static str {
    match check {
        SlugCheck::Free => "text-success-foreground",
        SlugCheck::Taken => "text-destructive-ink",
        _ => "text-muted-foreground",
    }
}

fn check_key_of(check: SlugCheck) -> &'static str {
    match check {
        SlugCheck::Checking => "checking",
        SlugCheck::Free => "free",
        SlugCheck::Taken => "taken",
        _ => "none",
    }
}

fn suggestion_of(slug: &str) -> String {
    format!("{slug}-team")
}

fn slug_shown_of(edited: Option<String>, name: &str) -> String {
    edited.unwrap_or_else(|| slug_of(name))
}

fn typed_slug_of(text: &str) -> String {
    let lower = text.to_lowercase();
    let dashed = lower.replace([' ', '_', '.'], "-");
    let is_allowed = |character: &char| character.is_ascii_alphanumeric() || *character == '-';
    dashed.chars().filter(is_allowed).collect()
}

fn name_shown_of(name: &str) -> String {
    let trimmed = name.trim();
    if trimmed.is_empty() {
        return "Your organisation".to_string();
    }
    trimmed.to_string()
}

fn name_problem_of(name: &str) -> Option<String> {
    if name.trim().is_empty() {
        return Some("Give your organisation a name".to_string());
    }
    None
}

fn check_glyph(check: SlugCheck) -> Element {
    match check {
        SlugCheck::Checking => rsx! {
            LoaderCircleIcon { class: "text-muted-foreground size-4 animate-spin" }
        },
        SlugCheck::Free => rsx! {
            CheckIcon { class: "text-success-foreground size-4" }
        },
        SlugCheck::Taken => rsx! {
            XIcon { class: "text-destructive-ink size-4" }
        },
        _ => rsx! {},
    }
}

#[component]
fn Mark(name: String, picture: Option<String>, class: &'static str) -> Element {
    rsx! {
        if let Some(url) = picture {
            img { src: url, alt: "", class }
        } else {
            CompanyMark { seed: name, class }
        }
    }
}

#[component]
fn Sketch(name: String, picture: Option<String>) -> Element {
    rsx! {
        div { "aria-hidden": "true", class: STAGE,
            div { class: "bg-card hairline-ring ring-border flex items-center gap-2 rounded-lg p-2",
                Mark { name: name.clone(), picture, class: "size-7 shrink-0 rounded-md object-cover" }
                span { class: "min-w-0 flex-1 truncate text-xs font-medium", "{name}" }
                ChevronsUpDownIcon { class: "text-muted-foreground size-3.5 shrink-0" }
            }
            div { class: "text-muted-foreground flex flex-col gap-3.5 px-2",
                div { class: "flex items-center gap-2.5",
                    HomeIcon { class: "size-4" }
                    span { class: SKETCH_LINE, style: "width:5rem" }
                }
                div { class: "flex items-center gap-2.5",
                    InboxIcon { class: "size-4" }
                    span { class: SKETCH_LINE, style: "width:3.5rem" }
                }
                div { class: "flex items-center gap-2.5",
                    UsersIcon { class: "size-4" }
                    span { class: SKETCH_LINE, style: "width:4.5rem" }
                }
                div { class: "flex items-center gap-2.5",
                    SettingsIcon { class: "size-4" }
                    span { class: SKETCH_LINE, style: "width:4rem" }
                }
            }
            p { class: "text-muted-foreground mt-auto text-xs text-pretty",
                "This is how your team will see it in the switcher"
            }
        }
    }
}

#[component]
pub fn AuthKit25() -> Element {
    let mut name = use_signal(String::new);
    let mut name_error = use_signal(|| None::<String>);
    let mut edited_slug = use_signal(|| None::<String>);
    let mut checked = use_signal(String::new);
    let mut picture = use_signal(|| None::<String>);
    let mut phase = use_signal(|| Phase::Editing);
    let timeouts = use_timeouts();
    let slug = use_memo(move || slug_shown_of(edited_slug(), &name.read()));
    let shown_slug = slug();
    let check = check_of(&shown_slug, &checked.read());
    let line = check_line_of(check, &shown_slug);
    let shown_name = name_shown_of(&name.read());
    let has_name_error = name_error.read().is_some();
    let is_taken = check == SlugCheck::Taken;
    let is_created = phase() == Phase::Created;
    let suggestion = suggestion_of(&shown_slug);
    let offered = suggestion.clone();
    let line_class = cn(&["text-xs", check_tone_of(check)]);

    use_cleanup_effect(move || {
        let current = slug();
        let finish = move || checked.set(current);
        let timer = start_timeout(finish, CHECK_MS);
        on_cleanup(move || timer.clear());
    });

    let submit = move |event: FormEvent| {
        event.prevent_default();
        let problem = name_problem_of(&name.peek());
        let has_problem = problem.is_some();
        name_error.set(problem);
        let is_free = check == SlugCheck::Free;
        let is_editing = *phase.peek() == Phase::Editing;
        let can_create = !has_problem && is_free && is_editing;
        if can_create {
            phase.set(Phase::Creating);
            timeouts.schedule(move || phase.set(Phase::Created), CREATE_MS);
        }
    };
    let change_slug = move |value: String| {
        let typed = typed_slug_of(&value);
        edited_slug.set(Some(typed));
    };
    let use_suggestion = move |_: MouseEvent| edited_slug.set(Some(offered.clone()));
    let start_again = move |_: MouseEvent| {
        name.set(String::new());
        edited_slug.set(None);
        picture.set(None);
        phase.set(Phase::Editing);
    };

    rsx! {
        section { "aria-label": "Create an organisation", class: SHELL,
            if is_created {
                div { class: "flex flex-col items-start justify-center gap-5 p-5 sm:p-6",
                    DrawnCheck { tone: DrawnCheckTone::Success }
                    div { class: "flex min-w-0 flex-col gap-1", role: "status",
                        h2 { class: "text-lg font-semibold text-balance", "{shown_name} is ready" }
                        p { class: "text-muted-foreground text-pretty",
                            "You are its owner. It lives at halden.example/{shown_slug}."
                        }
                    }
                    div { class: "flex flex-wrap gap-2",
                        Button {
                            onclick: move |_| {
                                toast::message("The organisation would open here", ToastOptions::new());
                            },
                            "Open organisation"
                        }
                        Button { variant: ButtonVariant::Ghost, onclick: start_again, "Create another" }
                    }
                }
            } else {
                form {
                    novalidate: true,
                    onsubmit: submit,
                    class: "flex min-w-0 flex-col gap-5 p-4 sm:p-6",
                    div { class: "flex flex-col gap-1",
                        h2 { class: "text-lg font-semibold text-balance", "Create an organisation" }
                        p { class: "text-muted-foreground text-pretty",
                            "A shared home for your projects, people and billing."
                        }
                    }
                    PicturePicker {
                        shape: PictureShape::Square,
                        label: "Organisation logo",
                        on_picture: move |url: Option<String>| picture.set(url),
                        fallback: rsx! {
                            ImagePlusIcon { class: "size-5" }
                        },
                    }
                    Field { invalid: has_name_error, class: "gap-0",
                        FieldLabel { class: "mb-1.5", "Name" }
                        Input {
                            autocomplete: "organization",
                            placeholder: "Fernhollow",
                            value: name(),
                            on_value_change: move |value: String| {
                                name.set(value);
                                name_error.set(None);
                            },
                        }
                        ErrorPresence { error: name_error() }
                    }
                    Field { invalid: is_taken, class: "gap-1.5",
                        FieldLabel { "Address" }
                        div { class: "relative",
                            span { class: "text-muted-foreground pointer-events-none absolute inset-y-0 start-0 flex items-center ps-2.5 text-base md:text-[13px]",
                                "halden.example/"
                            }
                            Input {
                                autocomplete: "off",
                                "spellcheck": "false",
                                placeholder: "fernhollow",
                                value: shown_slug.clone(),
                                on_value_change: change_slug,
                                class: "ps-[8.25rem] pe-9 md:ps-[6.75rem]",
                            }
                            span { class: "absolute inset-y-0 end-2.5 flex items-center",
                                Swap { swap_key: check_key_of(check), {check_glyph(check)} }
                            }
                        }
                        div { class: "flex min-h-7 flex-wrap items-center justify-between gap-2",
                            p { "aria-live": "polite", class: line_class, "{line}" }
                            if is_taken {
                                Button {
                                    r#type: "button",
                                    variant: ButtonVariant::Secondary,
                                    size: ButtonSize::Sm,
                                    class: cn(&["rounded-md", ENTER]),
                                    onclick: use_suggestion,
                                    "Use {suggestion}"
                                }
                            }
                        }
                    }
                    SubmitButton {
                        label: "Create organisation",
                        working_label: "Creating",
                        is_working: phase() == Phase::Creating,
                    }
                }
            }
            Sketch { name: shown_name, picture: picture() }
        }
    }
}

/// The parts this component shares with others of its category.
pub mod parts;
