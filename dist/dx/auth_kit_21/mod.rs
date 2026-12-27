use dioxus::prelude::*;
use ndekoui_dioxus::cn;
use ndekoui_dioxus::icons::{
    ChevronRightIcon, Icon, IconProps, KeyIcon, LockIcon, MailIcon, UserShieldIcon,
};

use crate::components::auth_kit_21::parts::done_step::DoneStep;
use crate::components::auth_kit_21::parts::password_field::PasswordField;
use crate::components::auth_kit_21::parts::preview_note::PreviewNote;
use crate::components::auth_kit_21::parts::step_action::StepAction;
use crate::components::auth_kit_21::parts::timing::use_after;
use crate::components::recipes::FOCUS_RING;
use crate::components::auth_card::{
    AuthCard, AuthHead, StepSwap, SubmitButton, clock_of, use_countdown,
};
use crate::components::status_orb::{StatusOrb, StatusOrbTone};

const LOCK_SECONDS: u32 = 45;

const WORK_MS: u64 = 900;

const TRIES: usize = 3;

const PREVIEW_PASSWORD: &str = "Harbour-lane-42";

const WAY_OUT: &str = "hover:bg-foreground/5 flex w-full items-center gap-3 rounded-lg px-3 py-2.5 text-start transition-colors duration-150";

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum WayOut {
    Link,
    Reset,
    Admin,
}

const WAYS_OUT: [WayOut; 3] = [WayOut::Link, WayOut::Reset, WayOut::Admin];

#[derive(Clone, Copy, PartialEq, Eq)]
enum Step {
    Locked,
    Password,
    Sent(WayOut),
    Done,
}

impl WayOut {
    fn icon(self) -> Icon {
        match self {
            WayOut::Link => MailIcon,
            WayOut::Reset => KeyIcon,
            WayOut::Admin => UserShieldIcon,
        }
    }

    fn title(self) -> &'static str {
        match self {
            WayOut::Link => "Email me an unlock link",
            WayOut::Reset => "Choose a new password",
            WayOut::Admin => "Ask an administrator",
        }
    }

    fn detail(self) -> &'static str {
        match self {
            WayOut::Link => "Opens the account right away",
            WayOut::Reset => "If you forgot the old one",
            WayOut::Admin => "They can unlock it from their side",
        }
    }

    fn sent_line(self) -> &'static str {
        match self {
            WayOut::Link => "Open the email we just sent. The lock ends as soon as you do.",
            WayOut::Reset => "Follow the email we just sent to choose a new password.",
            WayOut::Admin => "Your administrators have your request. You hear back by email.",
        }
    }
}

fn key_of(step: Step) -> &'static str {
    match step {
        Step::Locked => "locked",
        Step::Password => "password",
        Step::Sent(_) => "sent",
        Step::Done => "done",
    }
}

fn tries_line_of(tries: usize) -> String {
    if tries == 1 {
        return "Wrong password. One try left before the next lock".to_string();
    }
    format!("Wrong password. {tries} tries left")
}

#[component]
fn WayOutRow(way: WayOut, on_pick: EventHandler<WayOut>) -> Element {
    let glyph = way.icon()(IconProps {
        class: Some("text-muted-foreground size-4 shrink-0".to_string()),
        ..IconProps::default()
    });
    rsx! {
        li {
            button {
                r#type: "button",
                class: cn(&[WAY_OUT, FOCUS_RING]),
                onclick: move |_| on_pick.call(way),
                {glyph}
                span { class: "flex min-w-0 flex-1 flex-col",
                    span { class: "text-[13px] font-medium", "{way.title()}" }
                    span { class: "text-muted-foreground text-xs", "{way.detail()}" }
                }
                ChevronRightIcon { class: "text-muted-foreground size-4 shrink-0" }
            }
        }
    }
}

#[component]
pub fn AuthKit21() -> Element {
    let mut step = use_signal(|| Step::Locked);
    let mut seconds = use_countdown();
    let mut has_started = use_signal(|| false);
    let mut tries = use_signal(|| TRIES);
    let mut password = use_signal(String::new);
    let mut error = use_signal(|| None::<String>);
    let mut is_checking = use_signal(|| false);

    let mut lock = move || {
        seconds.set(LOCK_SECONDS);
        tries.set(TRIES);
        password.set(String::new());
        error.set(None);
        step.set(Step::Locked);
    };
    use_effect(move || {
        lock();
        has_started.set(true);
    });
    use_effect(move || {
        let is_locked = step() == Step::Locked;
        let is_over = seconds() == 0;
        let has_run_out = is_over && *has_started.peek();
        if is_locked && has_run_out {
            step.set(Step::Password);
        }
    });
    let check = move || {
        is_checking.set(false);
        let is_right = password.peek().as_str() == PREVIEW_PASSWORD;
        if is_right {
            step.set(Step::Done);
            return;
        }
        let left = *tries.peek() - 1;
        if left == 0 {
            lock();
            return;
        }
        tries.set(left);
        error.set(Some(tries_line_of(left)));
    };
    use_after(move || *is_checking.read(), WORK_MS, check);

    let change_password = move |text: String| {
        password.set(text);
        error.set(None);
    };
    let submit = move |event: FormEvent| {
        event.prevent_default();
        let has_password = !password.peek().is_empty();
        if !has_password {
            error.set(Some("Enter your password".to_string()));
            return;
        }
        is_checking.set(true);
    };
    let pick = move |way: WayOut| step.set(Step::Sent(way));
    let go_back = move |_: ()| step.set(Step::Locked);

    let current = step();
    let clock = clock_of(seconds());
    let shown_step = match current {
        Step::Locked => rsx! {
            AuthHead {
                mark: rsx! {
                    StatusOrb {
                        tone: StatusOrbTone::Warning,
                        glyph: rsx! {
                            LockIcon {}
                        },
                    }
                },
                title: "Too many tries",
                "We locked the account for a moment. Your work is safe and nobody got in."
            }
            div { class: "bg-foreground/[0.03] flex flex-col items-center rounded-lg px-4 py-4",
                span { class: "text-muted-foreground text-xs", "You can try again in" }
                span {
                    role: "timer",
                    class: "text-3xl font-semibold tracking-tight tabular-nums",
                    "{clock}"
                }
            }
            div { class: "flex flex-col gap-1",
                h3 { class: "text-muted-foreground text-xs font-medium", "Or do not wait" }
                ul { class: "-mx-3 flex flex-col",
                    for way in WAYS_OUT {
                        WayOutRow { key: "{way:?}", way, on_pick: pick }
                    }
                }
            }
        },
        Step::Password => rsx! {
            AuthHead { title: "You can try again", "Three tries before the next lock." }
            form {
                novalidate: true,
                onsubmit: submit,
                class: "flex flex-col gap-4",
                PasswordField {
                    label: "Password",
                    value: password(),
                    error: error(),
                    autocomplete: "current-password",
                    read_only: is_checking(),
                    on_value_change: change_password,
                }
                SubmitButton {
                    label: "Sign in",
                    working_label: "Checking",
                    is_working: is_checking(),
                }
            }
            PreviewNote { text: "The password this preview accepts is", secret: PREVIEW_PASSWORD }
        },
        Step::Sent(way) => rsx! {
            div { role: "status",
                AuthHead {
                    mark: rsx! {
                        StatusOrb { tone: StatusOrbTone::Info }
                    },
                    title: "Request sent",
                    "{way.sent_line()}"
                }
            }
            StepAction { on_action: go_back, "Back to the countdown" }
        },
        Step::Done => rsx! {
            DoneStep {
                title: "Unlocked, welcome back",
                action: "Lock it again",
                on_action: move |_| lock(),
                "We emailed you about the failed tries, in case they were not yours."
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
