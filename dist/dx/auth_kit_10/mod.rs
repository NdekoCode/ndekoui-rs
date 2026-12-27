use dioxus::prelude::*;
use ndekoui_dioxus::icons::{LockIcon, ShieldCheckIcon};
use ndekoui_dioxus::use_id;

use crate::components::auth_kit_10::parts::account_chip::AccountChip;
use crate::components::auth_kit_10::parts::done_step::DoneStep;
use crate::components::auth_kit_10::parts::step_action::StepAction;
use crate::components::auth_kit_10::parts::timing::use_after;
use crate::components::auth_card::{AuthCard, AuthHead, StepSwap, SubmitButton};
use crate::components::button::{Button, ButtonSize};
use crate::components::company_mark::{CompanyMark, CompanyMarkSize};
use crate::components::field::Field;
use crate::components::label::Label;
use crate::components::textarea::Textarea;

const REDIRECT_MS: u64 = 1600;

const ORGANIZATION: &str = "Fernhollow";

const EMAIL: &str = "joel.banza@fernhollow.example";

const METHODS: [Method; 3] = [
    Method {
        name: "Fernhollow single sign-on",
        is_allowed: true,
    },
    Method {
        name: "Password",
        is_allowed: false,
    },
    Method {
        name: "Email code",
        is_allowed: false,
    },
];

struct Method {
    name: &'static str,
    is_allowed: bool,
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Step {
    Notice,
    Redirecting,
    Asking,
    Asked,
    Done,
}

fn key_of(step: Step) -> &'static str {
    match step {
        Step::Notice | Step::Redirecting => "notice",
        Step::Asking => "asking",
        Step::Asked => "asked",
        Step::Done => "done",
    }
}

fn state_of(is_allowed: bool) -> &'static str {
    if is_allowed {
        return "Required";
    }
    "Turned off"
}

fn name_class_of(is_allowed: bool) -> &'static str {
    if is_allowed {
        return "min-w-0 flex-1 truncate font-medium";
    }
    "text-muted-foreground min-w-0 flex-1 truncate"
}

#[component]
fn MethodRow(index: usize) -> Element {
    let method = &METHODS[index];
    rsx! {
        li { class: "flex items-center gap-3 px-3 py-2.5",
            if method.is_allowed {
                ShieldCheckIcon { class: "text-success-foreground size-4 shrink-0" }
            } else {
                LockIcon { class: "text-muted-foreground size-4 shrink-0" }
            }
            span { class: name_class_of(method.is_allowed), "{method.name}" }
            span { class: "text-muted-foreground shrink-0 text-xs", "{state_of(method.is_allowed)}" }
        }
    }
}

#[component]
pub fn AuthKit10() -> Element {
    let reason_id = use_id();
    let mut step = use_signal(|| Step::Notice);
    let mut reason = use_signal(String::new);
    use_after(
        move || step() == Step::Redirecting,
        REDIRECT_MS,
        move || step.set(Step::Done),
    );
    let submit = move |event: FormEvent| {
        event.prevent_default();
        step.set(Step::Redirecting);
    };
    let go_back = move |_: ()| step.set(Step::Notice);
    let ask = move |_: ()| {
        reason.set(String::new());
        step.set(Step::Asking);
    };
    let send = move |_: MouseEvent| step.set(Step::Asked);

    let current = step();
    let is_redirecting = current == Step::Redirecting;
    let has_no_reason = reason.read().trim().is_empty();
    let shown_step = match current {
        Step::Notice | Step::Redirecting => rsx! {
            AuthHead {
                mark: rsx! {
                    CompanyMark { seed: ORGANIZATION, size: CompanyMarkSize::Lg }
                },
                title: "{ORGANIZATION} asks for single sign-on",
                "An administrator chose how people sign in. Your password still exists, it no longer opens this workspace."
            }
            AccountChip { name: "Joel Banza", email: EMAIL }
            ul {
                "aria-label": "Ways to sign in",
                class: "hairline-ring ring-border divide-border divide-y rounded-lg text-[13px]",
                for index in 0..METHODS.len() {
                    MethodRow { key: "{index}", index }
                }
            }
            form { onsubmit: submit,
                SubmitButton {
                    label: "Continue with {ORGANIZATION}",
                    working_label: "Opening {ORGANIZATION}",
                    is_working: is_redirecting,
                }
            }
            StepAction { is_quiet: true, disabled: is_redirecting, on_action: ask, "Ask for an exception" }
        },
        Step::Asking => rsx! {
            AuthHead {
                title: "Ask for an exception",
                "Your administrators see this message with your name and email."
            }
            Field { class: "gap-0",
                Label { r#for: "{reason_id}", class: "mb-1.5", "Why single sign-on does not work for you" }
                Textarea {
                    id: "{reason_id}",
                    value: reason(),
                    on_value_change: move |text: String| reason.set(text),
                    placeholder: "I am a contractor without a staff account",
                    class: "min-h-24",
                }
            }
            div { class: "flex flex-col gap-2",
                Button {
                    r#type: "button",
                    size: ButtonSize::Lg,
                    class: "w-full",
                    disabled: has_no_reason,
                    onclick: send,
                    "Send to administrators"
                }
                StepAction { is_quiet: true, on_action: go_back, "Back" }
            }
        },
        Step::Asked => rsx! {
            DoneStep {
                title: "Request sent",
                action: "Back to sign in",
                on_action: go_back,
                "You get an email at "
                span { class: "text-foreground [overflow-wrap:anywhere]", "{EMAIL}" }
                " when an administrator answers."
            }
        },
        Step::Done => rsx! {
            DoneStep {
                title: "Welcome to {ORGANIZATION}",
                action: "Sign out",
                on_action: go_back,
                "Signed in through your staff account."
            }
        },
    };

    rsx! {
        AuthCard {
            StepSwap { step_key: key_of(current), {shown_step} }
        }
    }
}

/// The parts this component shares with others of its category.
pub mod parts;
