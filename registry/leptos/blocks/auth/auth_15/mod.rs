pub mod data;
pub mod keypad;
pub mod parts;
pub mod phone;
pub mod rules;

use leptos::ev;
use leptos::prelude::*;
use ndekoui_leptos::icons::{ArrowLeftIcon, MapPinIcon, MountainIcon};

use crate::components::ui::auth_card::{ErrorPresence, SubmitButton};
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::components::ui::segments::{Segment, Segments};
use crate::components::ui::status_orb::{StatusOrb, StatusOrbTone};
use crate::components::ui::wash::{Wash, WashShape};

use self::data::{
    CHECK_MS, CODE_LENGTH, DELETE_KEY, PREVIEW_CODE, PRODUCT_NAME, SCREENS, Screen, WALKS,
    screen_of,
};
use self::keypad::{CodeSlots, Keypad};
use self::parts::{BrandLine, PreviewNote, TextField, focus_problem, use_delay};
use self::phone::Phone;
use self::rules::{email_problem_of, required_problem_of};

const SHOWN: &str = "flex w-full justify-center lg:w-auto";

const TUCKED: &str = "hidden w-full justify-center lg:flex lg:w-auto";

fn phone_class_of(screen: Screen, current: Screen) -> &'static str {
    if screen == current {
        return SHOWN;
    }
    TUCKED
}

fn segments_of() -> Vec<Segment> {
    let segments = SCREENS
        .iter()
        .map(|screen| Segment::new(screen.key(), screen.label()));
    segments.collect()
}

fn walk_view((name, line): (&'static str, &'static str)) -> impl IntoView {
    view! {
        <div class="bg-card hairline-ring ring-border flex items-center gap-3 rounded-xl p-3">
            <span
                aria-hidden="true"
                class="keycap-3d text-primary-ink flex size-9 shrink-0 items-center justify-center rounded-lg"
            >
                <MapPinIcon class="size-4" />
            </span>
            <div class="min-w-0">
                <p class="truncate text-[13px] font-medium">{name}</p>
                <p class="text-muted-foreground truncate text-xs">{line}</p>
            </div>
        </div>
    }
}

#[component]
fn WelcomeScreen(#[prop(into)] on_next: Callback<()>) -> impl IntoView {
    view! {
        <div class="relative isolate -mx-6 -mt-4 flex flex-1 flex-col justify-end gap-2 overflow-hidden px-6 pb-6">
            <Wash shape=WashShape::Cover />
            {WALKS.map(walk_view).collect_view()}
        </div>
        <div class="flex flex-col gap-4 pt-5">
            <div class="flex flex-col gap-1.5">
                <h2 class="text-xl font-semibold text-balance">"Find the next walk"</h2>
                <p class="text-muted-foreground text-[13px] text-pretty">
                    "Routes near you, sorted by how long you have."
                </p>
            </div>
            <Button
                size=ButtonSize::Lg
                class="w-full"
                on_click=move |_: ev::MouseEvent| on_next.run(())
            >
                "Get started"
            </Button>
        </div>
    }
}

#[component]
pub fn Auth15() -> impl IntoView {
    let screen = RwSignal::new(Screen::Welcome);
    let name = RwSignal::new(String::new());
    let name_error = RwSignal::new(None::<String>);
    let email = RwSignal::new(String::new());
    let email_error = RwSignal::new(None::<String>);
    let is_sent = RwSignal::new(false);
    let code = RwSignal::new(String::new());
    let code_error = RwSignal::new(None::<String>);
    let is_checking = RwSignal::new(false);
    let is_done = RwSignal::new(false);

    use_delay(is_checking, CHECK_MS, move || {
        is_checking.set(false);
        let is_right = code.with_untracked(|code| code == PREVIEW_CODE);
        if is_right {
            is_done.set(true);
            return;
        }
        code.set(String::new());
        code_error.set(Some("That code does not match".to_string()));
    });

    let send_code = move |event: ev::SubmitEvent| {
        event.prevent_default();
        let name_problem = name.with_untracked(|text| required_problem_of(text, "Enter your name"));
        let email_problem = email.with_untracked(|text| email_problem_of(text));
        let has_name_problem = name_problem.is_some();
        let has_email_problem = email_problem.is_some();
        name_error.set(name_problem);
        email_error.set(email_problem);
        if has_name_problem || has_email_problem {
            focus_problem();
            return;
        }
        code.set(String::new());
        code_error.set(None);
        is_done.set(false);
        is_sent.set(true);
        screen.set(Screen::Code);
    };

    let press = move |key: &'static str| {
        code_error.set(None);
        if key == DELETE_KEY {
            code.update(|code| {
                code.pop();
            });
            return;
        }
        let is_full = code.with_untracked(String::len) == CODE_LENGTH;
        if is_full {
            return;
        }
        code.update(|code| code.push_str(key));
        let is_complete = code.with_untracked(String::len) == CODE_LENGTH;
        if is_complete {
            is_checking.set(true);
        }
    };

    let start_again = move |_: ev::MouseEvent| {
        name.set(String::new());
        email.set(String::new());
        code.set(String::new());
        is_sent.set(false);
        is_done.set(false);
        screen.set(Screen::Welcome);
    };

    let change_screen = move |next: String| {
        if let Some(next) = screen_of(&next) {
            screen.set(next);
        }
    };

    let class_for = move |own: Screen| Signal::derive(move || phone_class_of(own, screen.get()));
    let screen_key = Signal::derive(move || screen.get().key().to_string());

    let done_screen = move || {
        let title = name.with_untracked(|name| format!("Lace up, {}", name.trim()));
        view! {
            <div class="flex flex-1 flex-col items-center justify-center gap-4 text-center">
                <StatusOrb tone=StatusOrbTone::Success />
                <h2 class="text-xl font-semibold text-balance">{title}</h2>
                <p class="text-muted-foreground text-[13px]">
                    "Three walks near you are saved for today."
                </p>
            </div>
            <Button
                variant=ButtonVariant::Outline
                size=ButtonSize::Lg
                class="w-full"
                on_click=start_again
            >
                "Start again"
            </Button>
        }
    };

    let keypad_screen = move || {
        let has_error = Signal::derive(move || code_error.with(Option::is_some));
        let sent_line = move || {
            let email = email.with(|email| email.trim().to_string());
            format!("Sent to {email}")
        };
        view! {
            <Button
                variant=ButtonVariant::Ghost
                size=ButtonSize::Icon
                attr:aria-label="Back to the account screen"
                class="-ml-2 lg:invisible"
                on_click=move |_: ev::MouseEvent| screen.set(Screen::Account)
            >
                <ArrowLeftIcon />
            </Button>
            <div class="flex flex-col gap-1.5 pt-3 pb-5">
                <h2 class="text-xl font-semibold">"Type the code"</h2>
                <p class="text-muted-foreground truncate text-[13px]">{sent_line}</p>
            </div>
            <CodeSlots code=code has_error=has_error />
            <div class="min-h-7 text-center">
                <ErrorPresence error=code_error />
            </div>
            <PreviewNote text="This preview accepts" secret=PREVIEW_CODE />
            <div class="mt-auto">
                <Keypad is_locked=is_checking on_key=press />
            </div>
        }
    };

    let empty_screen = move || {
        view! {
            <div class="flex flex-1 flex-col items-center justify-center gap-4 text-center">
                <h2 class="text-xl font-semibold text-balance">"No code yet"</h2>
                <p class="text-muted-foreground text-[13px] text-pretty">
                    "Fill in the account screen and the keypad opens here."
                </p>
                <Button
                    variant=ButtonVariant::Outline
                    class="lg:hidden"
                    on_click=move |_: ev::MouseEvent| screen.set(Screen::Account)
                >
                    "Go to the account screen"
                </Button>
            </div>
        }
    };

    let code_screen = move || {
        if is_done.get() {
            return done_screen().into_any();
        }
        if is_sent.get() {
            return keypad_screen().into_any();
        }
        empty_screen().into_any()
    };

    view! {
        <div
            data-auth-page="true"
            class="bg-sidebar text-foreground flex min-h-dvh w-full flex-col items-center gap-8 px-4 py-8"
        >
            <div class="flex flex-col items-center gap-3 text-center">
                <BrandLine name=PRODUCT_NAME>
                    <MountainIcon class="size-4" />
                </BrandLine>
                <h1 class="text-2xl font-semibold text-balance sm:text-3xl">
                    "Three taps to the first walk"
                </h1>
            </div>
            <Segments
                value=screen_key
                segments=segments_of()
                on_value_change=change_screen
                label="Screen shown"
                class="lg:hidden"
            />
            <main class="flex w-full max-w-5xl flex-1 items-center justify-center gap-6 lg:gap-8">
                <Phone label="Welcome screen" class=class_for(Screen::Welcome)>
                    <WelcomeScreen on_next=move |_: ()| screen.set(Screen::Account) />
                </Phone>
                <Phone label="Account screen" class=class_for(Screen::Account)>
                    <Button
                        variant=ButtonVariant::Ghost
                        size=ButtonSize::Icon
                        attr:aria-label="Back to the welcome screen"
                        class="-ml-2 lg:invisible"
                        on_click=move |_: ev::MouseEvent| screen.set(Screen::Welcome)
                    >
                        <ArrowLeftIcon />
                    </Button>
                    <div class="flex flex-col gap-1.5 pt-3 pb-6">
                        <h2 class="text-xl font-semibold">"Create your account"</h2>
                        <p class="text-muted-foreground text-[13px]">
                            "We send a short code to check your email."
                        </p>
                    </div>
                    <form
                        novalidate=true
                        on:submit=send_code
                        class="flex flex-1 flex-col gap-4"
                    >
                        <TextField
                            label="First name"
                            autocomplete="given-name"
                            placeholder="Oriane"
                            value=name
                            error=name_error
                        />
                        <TextField
                            label="Email"
                            kind="email"
                            autocomplete="email"
                            placeholder="name@company.com"
                            value=email
                            error=email_error
                        />
                        <SubmitButton
                            label="Send my code"
                            working_label="Sending"
                            is_working=false
                            class="mt-auto"
                        />
                    </form>
                </Phone>
                <Phone label="Code screen" class=class_for(Screen::Code)>
                    {code_screen}
                </Phone>
            </main>
        </div>
    }
}
