pub mod data;
pub mod keypad;
pub mod parts;
pub mod phone;
pub mod rules;

use dioxus::prelude::*;
use ndekoui_dioxus::icons::{ArrowLeftIcon, MapPinIcon, MountainIcon};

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

#[component]
fn WelcomeScreen(on_next: EventHandler<()>) -> Element {
    rsx! {
        div { class: "relative isolate -mx-6 -mt-4 flex flex-1 flex-col justify-end gap-2 overflow-hidden px-6 pb-6",
            Wash { shape: WashShape::Cover }
            for (name , line) in WALKS {
                div { key: "{name}", class: "bg-card hairline-ring ring-border flex items-center gap-3 rounded-xl p-3",
                    span { "aria-hidden": "true", class: "keycap-3d text-primary-ink flex size-9 shrink-0 items-center justify-center rounded-lg",
                        MapPinIcon { class: "size-4" }
                    }
                    div { class: "min-w-0",
                        p { class: "truncate text-[13px] font-medium", "{name}" }
                        p { class: "text-muted-foreground truncate text-xs", "{line}" }
                    }
                }
            }
        }
        div { class: "flex flex-col gap-4 pt-5",
            div { class: "flex flex-col gap-1.5",
                h2 { class: "text-xl font-semibold text-balance", "Find the next walk" }
                p { class: "text-muted-foreground text-[13px] text-pretty",
                    "Routes near you, sorted by how long you have."
                }
            }
            Button { size: ButtonSize::Lg, class: "w-full", onclick: move |_| on_next.call(()), "Get started" }
        }
    }
}

#[component]
pub fn Auth15() -> Element {
    let mut screen = use_signal(|| Screen::Welcome);
    let mut name = use_signal(String::new);
    let mut name_error = use_signal(|| None::<String>);
    let mut email = use_signal(String::new);
    let mut email_error = use_signal(|| None::<String>);
    let mut is_sent = use_signal(|| false);
    let mut code = use_signal(String::new);
    let mut code_error = use_signal(|| None::<String>);
    let mut is_checking = use_signal(|| false);
    let mut is_done = use_signal(|| false);

    use_delay(is_checking, CHECK_MS, move || {
        is_checking.set(false);
        let is_right = *code.peek() == PREVIEW_CODE;
        if is_right {
            is_done.set(true);
            return;
        }
        code.set(String::new());
        code_error.set(Some("That code does not match".to_string()));
    });

    let send_code = move |event: FormEvent| {
        event.prevent_default();
        let name_problem = required_problem_of(&name.peek(), "Enter your name");
        let email_problem = email_problem_of(&email.peek());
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
            code.write().pop();
            return;
        }
        let is_full = code.peek().len() == CODE_LENGTH;
        if is_full {
            return;
        }
        code.write().push_str(key);
        let is_complete = code.peek().len() == CODE_LENGTH;
        if is_complete {
            is_checking.set(true);
        }
    };

    let start_again = move |_| {
        name.set(String::new());
        email.set(String::new());
        code.set(String::new());
        is_sent.set(false);
        is_done.set(false);
        screen.set(Screen::Welcome);
    };

    let current = screen();
    let shown_email = email.read().trim().to_string();

    rsx! {
        div {
            "data-auth-page": "true",
            class: "bg-sidebar text-foreground flex min-h-dvh w-full flex-col items-center gap-8 px-4 py-8",
            div { class: "flex flex-col items-center gap-3 text-center",
                BrandLine { name: PRODUCT_NAME,
                    MountainIcon { class: "size-4" }
                }
                h1 { class: "text-2xl font-semibold text-balance sm:text-3xl", "Three taps to the first walk" }
            }
            Segments {
                value: current.key(),
                segments: segments_of(),
                on_value_change: move |next: String| {
                    if let Some(next) = screen_of(&next) {
                        screen.set(next);
                    }
                },
                label: "Screen shown",
                class: "lg:hidden",
            }
            main { class: "flex w-full max-w-5xl flex-1 items-center justify-center gap-6 lg:gap-8",
                Phone { label: "Welcome screen", class: phone_class_of(Screen::Welcome, current),
                    WelcomeScreen { on_next: move |_| screen.set(Screen::Account) }
                }
                Phone { label: "Account screen", class: phone_class_of(Screen::Account, current),
                    Button {
                        variant: ButtonVariant::Ghost,
                        size: ButtonSize::Icon,
                        aria_label: "Back to the welcome screen",
                        class: "-ml-2 lg:invisible",
                        onclick: move |_| screen.set(Screen::Welcome),
                        ArrowLeftIcon {}
                    }
                    div { class: "flex flex-col gap-1.5 pt-3 pb-6",
                        h2 { class: "text-xl font-semibold", "Create your account" }
                        p { class: "text-muted-foreground text-[13px]", "We send a short code to check your email." }
                    }
                    form { novalidate: true, onsubmit: send_code, class: "flex flex-1 flex-col gap-4",
                        TextField {
                            label: "First name",
                            autocomplete: "given-name",
                            placeholder: "Oriane",
                            value: name,
                            error: name_error,
                        }
                        TextField {
                            label: "Email",
                            kind: "email",
                            autocomplete: "email",
                            placeholder: "name@company.com",
                            value: email,
                            error: email_error,
                        }
                        SubmitButton {
                            label: "Send my code",
                            working_label: "Sending",
                            is_working: false,
                            class: "mt-auto",
                        }
                    }
                }
                Phone { label: "Code screen", class: phone_class_of(Screen::Code, current),
                    if is_done() {
                        div { class: "flex flex-1 flex-col items-center justify-center gap-4 text-center",
                            StatusOrb { tone: StatusOrbTone::Success }
                            h2 { class: "text-xl font-semibold text-balance", "Lace up, {name.read().trim()}" }
                            p { class: "text-muted-foreground text-[13px]", "Three walks near you are saved for today." }
                        }
                        Button {
                            variant: ButtonVariant::Outline,
                            size: ButtonSize::Lg,
                            class: "w-full",
                            onclick: start_again,
                            "Start again"
                        }
                    } else if is_sent() {
                        Button {
                            variant: ButtonVariant::Ghost,
                            size: ButtonSize::Icon,
                            aria_label: "Back to the account screen",
                            class: "-ml-2 lg:invisible",
                            onclick: move |_| screen.set(Screen::Account),
                            ArrowLeftIcon {}
                        }
                        div { class: "flex flex-col gap-1.5 pt-3 pb-5",
                            h2 { class: "text-xl font-semibold", "Type the code" }
                            p { class: "text-muted-foreground truncate text-[13px]", "Sent to {shown_email}" }
                        }
                        CodeSlots { code: code(), has_error: code_error.read().is_some() }
                        div { class: "min-h-7 text-center",
                            ErrorPresence { error: code_error() }
                        }
                        PreviewNote { text: "This preview accepts", secret: PREVIEW_CODE }
                        div { class: "mt-auto",
                            Keypad { is_locked: is_checking(), on_key: press }
                        }
                    } else {
                        div { class: "flex flex-1 flex-col items-center justify-center gap-4 text-center",
                            h2 { class: "text-xl font-semibold text-balance", "No code yet" }
                            p { class: "text-muted-foreground text-[13px] text-pretty",
                                "Fill in the account screen and the keypad opens here."
                            }
                            Button {
                                variant: ButtonVariant::Outline,
                                class: "lg:hidden",
                                onclick: move |_| screen.set(Screen::Account),
                                "Go to the account screen"
                            }
                        }
                    }
                }
            }
        }
    }
}
