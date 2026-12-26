use dioxus::prelude::*;
use ndekoui_dioxus::effect::{on_cleanup, start_timeout, use_cleanup_effect};
use ndekoui_dioxus::icons::{BoxIcon, FingerprintIcon, LoaderCircleIcon};
use ndekoui_dioxus::toast::{self, ToastOptions};

use crate::components::lib::brand_logos::{BrandLogo, BrandSlug};
use crate::components::ui::auth_card::{
    AuthCard, AuthDivider, AuthHead, AuthMark, ErrorPresence, SubmitButton,
};
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::components::ui::field::{Field, FieldLabel};
use crate::components::ui::input::Input;

const WORK_MS: u64 = 1100;

const PROVIDER: &str = "relative w-full";

const LAST_USED: &str = "bg-[color-mix(in_oklab,var(--primary)_12%,var(--card))] text-primary-ink absolute -top-2.5 right-2 rounded-sm px-1.5 py-0.5 text-[11px] leading-none font-medium";

#[derive(Clone, Copy, PartialEq, Eq)]
enum Way {
    Google,
    GitHub,
    Passkey,
    Email,
}

struct Provider {
    way: Way,
    brand: BrandSlug,
    label: &'static str,
    is_last_used: bool,
}

const PROVIDERS: [Provider; 2] = [
    Provider {
        way: Way::Google,
        brand: BrandSlug::Google,
        label: "Google",
        is_last_used: true,
    },
    Provider {
        way: Way::GitHub,
        brand: BrandSlug::GitHub,
        label: "GitHub",
        is_last_used: false,
    },
];

fn notice_of(way: Way) -> &'static str {
    match way {
        Way::Google => "Google would open here",
        Way::GitHub => "GitHub would open here",
        Way::Passkey => "Your device would ask for your passkey here",
        Way::Email => "The password step would open here",
    }
}

fn problem_of(email: &str) -> Option<String> {
    let trimmed = email.trim();
    if trimmed.is_empty() {
        return Some("Enter your email".to_string());
    }
    let has_at = trimmed.contains('@');
    let has_dot = trimmed.contains('.');
    let is_complete = has_at && has_dot;
    if !is_complete {
        return Some("Enter an email like name@company.com".to_string());
    }
    None
}

#[component]
pub fn AuthKit01() -> Element {
    let mut email = use_signal(String::new);
    let mut error = use_signal(|| None::<String>);
    let mut busy = use_signal(|| None::<Way>);
    let current = busy();
    let is_busy = current.is_some();
    let has_error = error.read().is_some();
    let is_sending = current == Some(Way::Email);
    let is_asking_passkey = current == Some(Way::Passkey);

    use_cleanup_effect(move || {
        let Some(way) = busy() else {
            return;
        };
        let finish = move || {
            busy.set(None);
            toast::message(notice_of(way), ToastOptions::new());
        };
        let timer = start_timeout(finish, WORK_MS);
        on_cleanup(move || timer.clear());
    });

    let change_email = move |value: String| {
        email.set(value);
        error.set(None);
    };
    let submit = move |event: FormEvent| {
        event.prevent_default();
        if busy.peek().is_some() {
            return;
        }
        let problem = problem_of(&email.peek());
        let is_ready = problem.is_none();
        error.set(problem);
        if is_ready {
            busy.set(Some(Way::Email));
        }
    };

    rsx! {
        AuthCard {
            footer: rsx! {
                "New to Halden? "
                Button {
                    variant: ButtonVariant::Link,
                    class: "h-auto px-0",
                    onclick: move |_| {
                        toast::message("The sign up screen would open here", ToastOptions::new());
                    },
                    "Create an account"
                }
            },
            AuthHead {
                mark: rsx! {
                    AuthMark {
                        BoxIcon {}
                    }
                },
                title: "Sign in to Halden",
                "Welcome back. Choose how you want to continue."
            }
            div { class: "grid grid-cols-2 gap-2",
                for provider in PROVIDERS.iter() {
                    Button {
                        key: "{provider.label}",
                        variant: ButtonVariant::Outline,
                        size: ButtonSize::Lg,
                        disabled: is_busy,
                        class: PROVIDER,
                        onclick: move |_| busy.set(Some(provider.way)),
                        if current == Some(provider.way) {
                            LoaderCircleIcon { class: "animate-spin" }
                        } else {
                            BrandLogo { brand: provider.brand }
                        }
                        "{provider.label}"
                        if provider.is_last_used {
                            span { class: LAST_USED, "Last used" }
                        }
                    }
                }
            }
            AuthDivider { label: "or with your email" }
            form {
                novalidate: true,
                onsubmit: submit,
                class: "flex flex-col gap-4",
                Field { invalid: has_error, class: "gap-0",
                    FieldLabel { class: "mb-1.5", "Email" }
                    Input {
                        r#type: "email",
                        inputmode: "email",
                        autocomplete: "username webauthn",
                        placeholder: "name@company.com",
                        value: email(),
                        on_value_change: change_email,
                    }
                    ErrorPresence { error: error() }
                }
                SubmitButton {
                    label: "Continue",
                    working_label: "Checking",
                    is_working: is_sending,
                    disabled: is_busy,
                }
                Button {
                    r#type: "button",
                    variant: ButtonVariant::Ghost,
                    size: ButtonSize::Lg,
                    disabled: is_busy,
                    onclick: move |_| busy.set(Some(Way::Passkey)),
                    if is_asking_passkey {
                        LoaderCircleIcon { class: "animate-spin" }
                    } else {
                        FingerprintIcon {}
                    }
                    "Use a passkey"
                }
            }
        }
    }
}
