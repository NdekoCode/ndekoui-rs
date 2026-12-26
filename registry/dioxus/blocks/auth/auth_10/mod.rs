pub mod data;
pub mod inbox;
pub mod parts;
pub mod password_field;
pub mod rules;

use dioxus::prelude::*;
use ndekoui_dioxus::icons::{ArrowLeftIcon, CheckIcon, UmbrellaIcon};

use crate::components::ui::animated_size::AnimatedSize;
use crate::components::ui::auth_card::{StepSwap, SubmitButton, clock_of, use_countdown};
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::components::ui::chat_motion::Swap;
use crate::components::ui::status_orb::{StatusOrb, StatusOrbTone};

use self::data::{JOURNEY, PRODUCT_NAME, RESEND_SECONDS, Stage, WORK_MS, sent_line_of};
use self::inbox::InboxWindow;
use self::parts::{BrandLine, StepTitle, TextField, focus_problem, use_delay};
use self::password_field::{PasswordField, RuleList};
use self::rules::{email_problem_of, password_problem_of};

const DOT_IDLE: &str = "bg-foreground/[0.04] text-muted-foreground flex size-6 shrink-0 items-center justify-center rounded-full text-xs font-medium tabular-nums transition-colors duration-200";

const DOT_CURRENT: &str = "bg-primary text-primary-foreground flex size-6 shrink-0 items-center justify-center rounded-full text-xs font-medium tabular-nums transition-colors duration-200";

const DOT_PAST: &str = "bg-success/10 text-success-foreground flex size-6 shrink-0 items-center justify-center rounded-full text-xs font-medium tabular-nums transition-colors duration-200";

fn is_past(stage: Stage, current: Stage) -> bool {
    let is_finished = current == Stage::Done;
    stage < current || is_finished
}

fn dot_class_of(stage: Stage, current: Stage) -> &'static str {
    if is_past(stage, current) {
        return DOT_PAST;
    }
    if stage == current {
        return DOT_CURRENT;
    }
    DOT_IDLE
}

fn label_class_of(stage: Stage, current: Stage) -> &'static str {
    if stage == current {
        return "text-foreground text-[13px] font-medium transition-colors duration-200 max-sm:sr-only";
    }
    "text-muted-foreground text-[13px] transition-colors duration-200 max-sm:sr-only"
}

fn current_mark_of(stage: Stage, current: Stage) -> Option<&'static str> {
    (stage == current).then_some("step")
}

fn resend_label_of(seconds: u32) -> String {
    if seconds == 0 {
        return "Send a new link".to_string();
    }
    let clock = clock_of(seconds);
    format!("New link in {clock}")
}

#[component]
fn Journey(current: Stage) -> Element {
    rsx! {
        ol { aria_label: "Password reset", class: "flex flex-wrap items-center gap-x-5 gap-y-2",
            for (index , (stage , label)) in JOURNEY.into_iter().enumerate() {
                li {
                    key: "{label}",
                    aria_current: current_mark_of(stage, current),
                    class: "flex items-center gap-2",
                    span { "aria-hidden": "true", class: dot_class_of(stage, current),
                        Swap { swap_key: is_past(stage, current).to_string(),
                            if is_past(stage, current) {
                                CheckIcon { class: "size-3.5" }
                            } else {
                                "{index + 1}"
                            }
                        }
                    }
                    span { class: label_class_of(stage, current), "{label}" }
                }
            }
        }
    }
}

#[component]
pub fn Auth10() -> Element {
    let mut stage = use_signal(|| Stage::Forgot);
    let mut has_moved = use_signal(|| false);
    let mut is_working = use_signal(|| false);
    let mut sent_count = use_signal(|| 0_u32);
    let mut seconds = use_countdown();
    let email = use_signal(String::new);
    let mut email_error = use_signal(|| None::<String>);
    let mut password = use_signal(String::new);
    let mut password_error = use_signal(|| None::<String>);
    let mut repeated = use_signal(String::new);
    let mut repeated_error = use_signal(|| None::<String>);

    let mut mark_sent = move || {
        sent_count += 1;
        seconds.set(RESEND_SECONDS);
        stage.set(Stage::Sent);
    };

    use_delay(is_working, WORK_MS, move || {
        is_working.set(false);
        has_moved.set(true);
        let was_choosing = *stage.peek() == Stage::Choose;
        if was_choosing {
            stage.set(Stage::Done);
            return;
        }
        mark_sent();
    });

    let ask_link = move |event: FormEvent| {
        event.prevent_default();
        if is_working() {
            return;
        }
        let problem = email_problem_of(&email.peek());
        let has_problem = problem.is_some();
        email_error.set(problem);
        if has_problem {
            focus_problem();
            return;
        }
        is_working.set(true);
    };

    let save_password = move |event: FormEvent| {
        event.prevent_default();
        if is_working() {
            return;
        }
        let password_problem = password_problem_of(&password.peek());
        let is_same = *password.peek() == *repeated.peek();
        let repeated_problem = (!is_same).then(|| "The two passwords are different".to_string());
        let has_password_problem = password_problem.is_some();
        password_error.set(password_problem);
        repeated_error.set(repeated_problem);
        if has_password_problem || !is_same {
            focus_problem();
            return;
        }
        is_working.set(true);
    };

    let open_link = move |_| {
        password.set(String::new());
        repeated.set(String::new());
        stage.set(Stage::Choose);
    };

    let mut start_again = move || {
        has_moved.set(true);
        stage.set(Stage::Forgot);
    };

    let current = stage();
    let takes_focus = *has_moved.peek();
    let shown_email = email.read().trim().to_string();

    let shown_step = match current {
        Stage::Forgot => rsx! {
            StepTitle { title: "Forgot your password?", takes_focus,
                "Tell us the email you sign in with and we send a link."
            }
            form {
                novalidate: true,
                onsubmit: ask_link,
                class: "flex flex-col gap-4",
                TextField {
                    label: "Email",
                    kind: "email",
                    autocomplete: "username",
                    placeholder: "name@company.com",
                    value: email,
                    error: email_error,
                    read_only: is_working(),
                }
                SubmitButton {
                    label: "Send the link",
                    working_label: "Sending the link",
                    is_working: is_working(),
                }
            }
        },
        Stage::Sent => rsx! {
            StepTitle { title: "Check your inbox", takes_focus: true,
                "We wrote to "
                span { class: "text-foreground font-medium break-all", "{shown_email}" }
                ". {sent_line_of(sent_count())} Press the button inside the email to go on."
            }
            div { class: "flex flex-wrap gap-2",
                Button {
                    variant: ButtonVariant::Outline,
                    size: ButtonSize::Lg,
                    disabled: seconds() > 0,
                    focusable_when_disabled: true,
                    onclick: move |_| mark_sent(),
                    span { class: "tabular-nums", {resend_label_of(seconds())} }
                }
                Button {
                    variant: ButtonVariant::Ghost,
                    size: ButtonSize::Lg,
                    onclick: move |_| start_again(),
                    ArrowLeftIcon {}
                    "Use another email"
                }
            }
        },
        Stage::Choose => rsx! {
            StepTitle { title: "Choose a new password", takes_focus: true,
                "Every other device is signed out once you save it."
            }
            form {
                novalidate: true,
                onsubmit: save_password,
                class: "flex flex-col gap-4",
                PasswordField {
                    label: "New password",
                    autocomplete: "new-password",
                    value: password,
                    error: password_error,
                    read_only: is_working(),
                }
                RuleList { password }
                PasswordField {
                    label: "Repeat it",
                    autocomplete: "new-password",
                    value: repeated,
                    error: repeated_error,
                    read_only: is_working(),
                }
                SubmitButton {
                    label: "Save password",
                    working_label: "Saving password",
                    is_working: is_working(),
                }
            }
        },
        Stage::Done => rsx! {
            StatusOrb { tone: StatusOrbTone::Success }
            StepTitle { title: "All set", takes_focus: true,
                "Your new password works from now on. The link in the email is closed."
            }
            Button {
                size: ButtonSize::Lg,
                class: "w-full",
                onclick: move |_| start_again(),
                "Back to the start"
            }
        },
    };

    rsx! {
        div {
            "data-auth-page": "true",
            class: "bg-sidebar text-foreground flex min-h-dvh w-full flex-col gap-10 px-4 py-6 sm:px-8",
            header { class: "mx-auto flex w-full max-w-5xl flex-wrap items-center justify-between gap-4",
                BrandLine { name: PRODUCT_NAME,
                    UmbrellaIcon { class: "size-4" }
                }
                Journey { current }
            }
            main { class: "mx-auto grid w-full max-w-5xl flex-1 items-start gap-10 lg:grid-cols-[minmax(0,1fr)_minmax(0,1.1fr)] lg:items-center lg:gap-16",
                AnimatedSize { content_class: "relative",
                    StepSwap { step_key: current.key(), {shown_step} }
                }
                InboxWindow { stage: current, email: shown_email, on_open_link: open_link }
            }
        }
    }
}
