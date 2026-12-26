use leptos::prelude::*;
use ndekoui_leptos::cn;
use ndekoui_leptos::effect::start_timeout;
use ndekoui_leptos::icons::{
    CheckIcon, ChevronsUpDownIcon, HomeIcon, ImagePlusIcon, InboxIcon, LoaderCircleIcon,
    SettingsIcon, UsersIcon, XIcon,
};
use ndekoui_leptos::toast::{self, ToastOptions};

use crate::components::auth_kit::parts::account_kit::{ENTER, slug_of};
use crate::components::auth_kit::parts::account_picture::{PicturePicker, PictureShape};
use crate::components::hooks::use_timeouts::use_timeouts;
use crate::components::ui::auth_card::{ErrorPresence, SubmitButton};
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::components::ui::chat_motion::Swap;
use crate::components::ui::company_mark::CompanyMark;
use crate::components::ui::drawn_check::{DrawnCheck, DrawnCheckTone};
use crate::components::ui::field::{Field, FieldLabel};
use crate::components::ui::input::Input;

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

fn check_glyph(check: SlugCheck) -> AnyView {
    match check {
        SlugCheck::Checking => {
            view! { <LoaderCircleIcon class="text-muted-foreground size-4 animate-spin" /> }
                .into_any()
        }
        SlugCheck::Free => {
            view! { <CheckIcon class="text-success-foreground size-4" /> }.into_any()
        }
        SlugCheck::Taken => view! { <XIcon class="text-destructive-ink size-4" /> }.into_any(),
        _ => ().into_any(),
    }
}

#[component]
fn Mark(
    #[prop(into)] name: Signal<String>,
    #[prop(into)] picture: Signal<Option<String>>,
    class: &'static str,
) -> impl IntoView {
    move || {
        let Some(url) = picture.get() else {
            return view! { <CompanyMark seed=name class=class /> }.into_any();
        };
        view! { <img src=url alt="" class=class /> }.into_any()
    }
}

#[component]
fn Sketch(
    #[prop(into)] name: Signal<String>,
    #[prop(into)] picture: Signal<Option<String>>,
) -> impl IntoView {
    view! {
        <div aria-hidden="true" class=STAGE>
            <div class="bg-card hairline-ring ring-border flex items-center gap-2 rounded-lg p-2">
                <Mark
                    name=name
                    picture=picture
                    class="size-7 shrink-0 rounded-md object-cover"
                />
                <span class="min-w-0 flex-1 truncate text-xs font-medium">{move || name.get()}</span>
                <ChevronsUpDownIcon class="text-muted-foreground size-3.5 shrink-0" />
            </div>
            <div class="text-muted-foreground flex flex-col gap-3.5 px-2">
                <div class="flex items-center gap-2.5">
                    <HomeIcon class="size-4" />
                    <span class=SKETCH_LINE style="width:5rem" />
                </div>
                <div class="flex items-center gap-2.5">
                    <InboxIcon class="size-4" />
                    <span class=SKETCH_LINE style="width:3.5rem" />
                </div>
                <div class="flex items-center gap-2.5">
                    <UsersIcon class="size-4" />
                    <span class=SKETCH_LINE style="width:4.5rem" />
                </div>
                <div class="flex items-center gap-2.5">
                    <SettingsIcon class="size-4" />
                    <span class=SKETCH_LINE style="width:4rem" />
                </div>
            </div>
            <p class="text-muted-foreground mt-auto text-xs text-pretty">
                "This is how your team will see it in the switcher"
            </p>
        </div>
    }
}

#[component]
pub fn AuthKit25() -> impl IntoView {
    let name = RwSignal::new(String::new());
    let name_error = RwSignal::new(None::<String>);
    let edited_slug = RwSignal::new(None::<String>);
    let checked = RwSignal::new(String::new());
    let picture = RwSignal::new(None::<String>);
    let phase = RwSignal::new(Phase::Editing);
    let timeouts = use_timeouts();
    let slug = Memo::new(move |_| {
        let edited = edited_slug.get();
        name.with(|name| slug_shown_of(edited, name))
    });
    let check = Memo::new(move |_| {
        let current = slug.get();
        checked.with(|checked| check_of(&current, checked))
    });
    let line = move || slug.with(|slug| check_line_of(check.get(), slug));
    let shown_name = Signal::derive(move || name.with(|name| name_shown_of(name)));
    let shown_slug = Signal::derive(move || slug.get());
    let has_name_error = Signal::derive(move || name_error.with(Option::is_some));
    let is_taken = Signal::derive(move || check.get() == SlugCheck::Taken);
    let is_creating = Signal::derive(move || phase.get() == Phase::Creating);
    let is_created = Memo::new(move |_| phase.get() == Phase::Created);
    let suggestion = move || slug.with(|slug| suggestion_of(slug));
    let check_key = Signal::derive(move || check_key_of(check.get()).to_string());
    let line_class = move || cn(&["text-xs", check_tone_of(check.get())]);

    Effect::new(move |_| {
        let current = slug.get();
        let finish = move || checked.set(current);
        let timer = start_timeout(finish, CHECK_MS);
        on_cleanup(move || timer.clear());
    });

    let submit = move |event: leptos::ev::SubmitEvent| {
        event.prevent_default();
        let problem = name.with_untracked(|name| name_problem_of(name));
        let has_problem = problem.is_some();
        name_error.set(problem);
        let is_free = check.get_untracked() == SlugCheck::Free;
        let is_editing = phase.get_untracked() == Phase::Editing;
        let can_create = !has_problem && is_free && is_editing;
        if can_create {
            phase.set(Phase::Creating);
            timeouts.schedule(move || phase.set(Phase::Created), CREATE_MS);
        }
    };
    let start_again = move |_: leptos::ev::MouseEvent| {
        name.set(String::new());
        edited_slug.set(None);
        picture.set(None);
        phase.set(Phase::Editing);
    };
    let open = move |_: leptos::ev::MouseEvent| {
        toast::message("The organisation would open here", ToastOptions::new());
    };
    let change_name = move |value: String| {
        name.set(value);
        name_error.set(None);
    };
    let change_slug = move |value: String| {
        let typed = typed_slug_of(&value);
        edited_slug.set(Some(typed));
    };
    let use_suggestion = move |_: leptos::ev::MouseEvent| edited_slug.set(Some(suggestion()));
    let change_picture = move |url: Option<String>| picture.set(url);
    let created_title = move || format!("{} is ready", shown_name.get());
    let created_line = move || {
        let address = slug.get();
        format!("You are its owner. It lives at halden.example/{address}.")
    };

    let form = move || {
        view! {
            <form
                novalidate=true
                on:submit=submit
                class="flex min-w-0 flex-col gap-5 p-4 sm:p-6"
            >
                <div class="flex flex-col gap-1">
                    <h2 class="text-lg font-semibold text-balance">"Create an organisation"</h2>
                    <p class="text-muted-foreground text-pretty">
                        "A shared home for your projects, people and billing."
                    </p>
                </div>
                <PicturePicker
                    shape=PictureShape::Square
                    label="Organisation logo"
                    on_picture=change_picture
                    fallback=|| view! { <ImagePlusIcon class="size-5" /> }
                />
                <Field invalid=has_name_error class="gap-0">
                    <FieldLabel class="mb-1.5">"Name"</FieldLabel>
                    <Input
                        attr:autocomplete="organization"
                        attr:placeholder="Fernhollow"
                        value=name
                        on_value_change=change_name
                    />
                    <ErrorPresence error=name_error />
                </Field>
                <Field invalid=is_taken class="gap-1.5">
                    <FieldLabel>"Address"</FieldLabel>
                    <div class="relative">
                        <span class="text-muted-foreground pointer-events-none absolute inset-y-0 start-0 flex items-center ps-2.5 text-base md:text-[13px]">
                            "halden.example/"
                        </span>
                        <Input
                            attr:autocomplete="off"
                            attr:spellcheck="false"
                            attr:placeholder="fernhollow"
                            value=shown_slug
                            on_value_change=change_slug
                            class="ps-[8.25rem] pe-9 md:ps-[6.75rem]"
                        />
                        <span class="absolute inset-y-0 end-2.5 flex items-center">
                            <Swap swap_key=check_key>{move || check_glyph(check.get())}</Swap>
                        </span>
                    </div>
                    <div class="flex min-h-7 flex-wrap items-center justify-between gap-2">
                        <p aria-live="polite" class=line_class>
                            {line}
                        </p>
                        <Show when=move || is_taken.get()>
                            <Button
                                r#type="button"
                                variant=ButtonVariant::Secondary
                                size=ButtonSize::Sm
                                class=cn(&["rounded-md", ENTER])
                                on_click=use_suggestion
                            >
                                "Use "
                                {suggestion}
                            </Button>
                        </Show>
                    </div>
                </Field>
                <SubmitButton
                    label="Create organisation"
                    working_label="Creating"
                    is_working=is_creating
                />
            </form>
        }
    };

    view! {
        <section aria-label="Create an organisation" class=SHELL>
            <Show when=move || is_created.get() fallback=form>
                <div class="flex flex-col items-start justify-center gap-5 p-5 sm:p-6">
                    <DrawnCheck tone=DrawnCheckTone::Success />
                    <div role="status" class="flex min-w-0 flex-col gap-1">
                        <h2 class="text-lg font-semibold text-balance">{created_title}</h2>
                        <p class="text-muted-foreground text-pretty">{created_line}</p>
                    </div>
                    <div class="flex flex-wrap gap-2">
                        <Button on_click=open>"Open organisation"</Button>
                        <Button variant=ButtonVariant::Ghost on_click=start_again>
                            "Create another"
                        </Button>
                    </div>
                </div>
            </Show>
            <Sketch name=shown_name picture=picture />
        </section>
    }
}
