use leptos::ev;
use leptos::prelude::*;
use ndekoui_leptos::effect::start_timeout;
use ndekoui_leptos::icons::{CheckIcon, LoaderCircleIcon, XIcon};

use crate::components::auth_kit::parts::account_picture::{PicturePicker, PictureShape};
use crate::components::hooks::use_timeouts::use_timeouts;
use crate::components::ui::auth_card::{AuthCard, AuthHead, ErrorPresence, StepSwap, SubmitButton};
use crate::components::ui::avatar::Avatar;
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::components::ui::chat_motion::Swap;
use crate::components::ui::field::{Field, FieldLabel};
use crate::components::ui::input::Input;

const CHECK_MS: u64 = 500;

const SAVE_MS: u64 = 1100;

const MIN_USERNAME: usize = 3;

const MAX_USERNAME: usize = 20;

const TAKEN: [&str; 3] = ["ines", "admin", "halden"];

#[derive(Clone, Copy, PartialEq, Eq)]
enum NameCheck {
    Empty,
    Short,
    Checking,
    Free,
    Taken,
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Phase {
    Editing,
    Saving,
    Saved,
}

fn check_of(username: &str, checked: &str) -> NameCheck {
    if username.is_empty() {
        return NameCheck::Empty;
    }
    if username.len() < MIN_USERNAME {
        return NameCheck::Short;
    }
    if username != checked {
        return NameCheck::Checking;
    }
    if TAKEN.contains(&username) {
        return NameCheck::Taken;
    }
    NameCheck::Free
}

fn line_of(check: NameCheck, username: &str) -> String {
    match check {
        NameCheck::Empty => "People mention you with it. You can change it later.".to_string(),
        NameCheck::Short => format!("At least {MIN_USERNAME} characters"),
        NameCheck::Checking => "Checking".to_string(),
        NameCheck::Free => format!("@{username} is yours"),
        NameCheck::Taken => format!("@{username} belongs to someone else"),
    }
}

fn tone_of(check: NameCheck) -> &'static str {
    match check {
        NameCheck::Free => "text-success-foreground text-xs",
        NameCheck::Taken => "text-destructive-ink text-xs",
        _ => "text-muted-foreground text-xs",
    }
}

fn key_of(check: NameCheck) -> &'static str {
    match check {
        NameCheck::Checking => "checking",
        NameCheck::Free => "free",
        NameCheck::Taken => "taken",
        _ => "none",
    }
}

fn username_of(text: &str) -> String {
    let lower = text.to_lowercase();
    let is_allowed = |character: &char| character.is_ascii_alphanumeric() || *character == '_';
    let allowed = lower.chars().filter(is_allowed);
    allowed.take(MAX_USERNAME).collect()
}

fn name_problem_of(name: &str) -> Option<String> {
    if name.trim().is_empty() {
        return Some("Tell people what to call you".to_string());
    }
    None
}

fn seed_of(name: &str) -> String {
    let trimmed = name.trim();
    if trimmed.is_empty() {
        return "New person".to_string();
    }
    trimmed.to_string()
}

fn step_key_of(phase: Phase) -> &'static str {
    if phase == Phase::Saved {
        return "saved";
    }
    "form"
}

fn check_glyph(check: NameCheck) -> AnyView {
    match check {
        NameCheck::Checking => {
            view! { <LoaderCircleIcon class="text-muted-foreground size-4 animate-spin" /> }
                .into_any()
        }
        NameCheck::Free => {
            view! { <CheckIcon class="text-success-foreground size-4" /> }.into_any()
        }
        NameCheck::Taken => view! { <XIcon class="text-destructive-ink size-4" /> }.into_any(),
        _ => ().into_any(),
    }
}

#[component]
pub fn AuthKit45() -> impl IntoView {
    let picture = RwSignal::new(None::<String>);
    let name = RwSignal::new(String::new());
    let name_error = RwSignal::new(None::<String>);
    let username = RwSignal::new(String::new());
    let checked = RwSignal::new(String::new());
    let phase = RwSignal::new(Phase::Editing);
    let timeouts = use_timeouts();
    let check = Memo::new(move |_| {
        let current = username.get();
        checked.with(|checked| check_of(&current, checked))
    });
    let is_taken = Signal::derive(move || check.get() == NameCheck::Taken);
    let is_unready = Signal::derive(move || check.get() != NameCheck::Free);
    let is_saving = Signal::derive(move || phase.get() == Phase::Saving);
    let has_error = Signal::derive(move || name_error.with(Option::is_some));
    let seed = Signal::derive(move || name.with(|name| seed_of(name)));
    let check_key = Signal::derive(move || key_of(check.get()).to_string());
    let line = move || username.with(|username| line_of(check.get(), username));
    let step_key = Signal::derive(move || step_key_of(phase.get()));
    let shown_key = Memo::new(move |_| step_key_of(phase.get()));

    Effect::new(move |_| {
        let current = username.get();
        let finish = move || checked.set(current);
        let timer = start_timeout(finish, CHECK_MS);
        on_cleanup(move || timer.clear());
    });

    let submit = move |event: ev::SubmitEvent| {
        event.prevent_default();
        let problem = name.with_untracked(|name| name_problem_of(name));
        let has_problem = problem.is_some();
        name_error.set(problem);
        let is_free = check.get_untracked() == NameCheck::Free;
        let is_editing = phase.get_untracked() == Phase::Editing;
        let can_save = !has_problem && is_free && is_editing;
        if can_save {
            phase.set(Phase::Saving);
            timeouts.schedule(move || phase.set(Phase::Saved), SAVE_MS);
        }
    };
    let edit = move |_: ev::MouseEvent| {
        picture.set(None);
        phase.set(Phase::Editing);
    };
    let change_picture = move |url: Option<String>| picture.set(url);
    let change_name = move |value: String| {
        name.set(value);
        name_error.set(None);
    };
    let change_username = move |value: String| username.set(username_of(&value));
    let portrait = move || {
        let Some(url) = picture.get() else {
            return view! { <Avatar seed=seed class="size-20" /> }.into_any();
        };
        view! { <img src=url alt="" class="size-20 rounded-full object-cover" /> }.into_any()
    };
    let saved_step = move || {
        view! {
            <div role="status" class="flex flex-col items-center gap-3 text-center">
                {portrait}
                <div class="flex min-w-0 flex-col gap-0.5">
                    <h2 class="text-lg font-semibold text-balance">{move || seed.get()}</h2>
                    <p class="text-muted-foreground text-[13px]">"@" {move || username.get()}</p>
                </div>
            </div>
            <Button
                variant=ButtonVariant::Outline
                size=ButtonSize::Lg
                class="w-full"
                on_click=edit
            >
                "Edit the profile"
            </Button>
        }
        .into_any()
    };
    let form_step = move || {
        view! {
            <AuthHead title="Complete your profile">"This is how colleagues recognise you."</AuthHead>
            <form novalidate=true on:submit=submit class="flex flex-col gap-5">
                <PicturePicker
                    shape=PictureShape::Round
                    label="Your picture"
                    on_picture=change_picture
                    fallback=move || view! { <Avatar seed=seed class="size-full" /> }
                />
                <Field invalid=has_error class="gap-0">
                    <FieldLabel class="mb-1.5">"Display name"</FieldLabel>
                    <Input
                        attr:autocomplete="name"
                        attr:placeholder="Ines Valcourt"
                        value=name
                        on_value_change=change_name
                    />
                    <ErrorPresence error=name_error />
                </Field>
                <Field invalid=is_taken class="gap-1.5">
                    <FieldLabel>"Username"</FieldLabel>
                    <div class="relative">
                        <span class="text-muted-foreground pointer-events-none absolute inset-y-0 start-2.5 flex items-center text-base md:text-[13px]">
                            "@"
                        </span>
                        <Input
                            attr:autocomplete="username"
                            attr:autocapitalize="none"
                            attr:spellcheck="false"
                            attr:placeholder="ines_v"
                            value=username
                            on_value_change=change_username
                            class="ps-8 pe-9 md:ps-7"
                        />
                        <span class="absolute inset-y-0 end-2.5 flex items-center">
                            <Swap swap_key=check_key>{move || check_glyph(check.get())}</Swap>
                        </span>
                    </div>
                    <p aria-live="polite" class=move || tone_of(check.get())>
                        {line}
                    </p>
                </Field>
                <SubmitButton
                    label="Save and continue"
                    working_label="Saving"
                    is_working=is_saving
                    disabled=is_unready
                />
            </form>
        }
        .into_any()
    };
    let step = move || match shown_key.get() {
        "saved" => saved_step(),
        _ => form_step(),
    };

    view! {
        <AuthCard>
            <StepSwap step_key=step_key>{step}</StepSwap>
        </AuthCard>
    }
}
