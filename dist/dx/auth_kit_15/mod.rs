use dioxus::prelude::*;
use ndekoui_dioxus::cn;
use ndekoui_dioxus::icons::{
    ChevronRightIcon, FileTextIcon, Icon, IconProps, KeyIcon, MessageSquareTextIcon, SmartphoneIcon,
};
use ndekoui_dioxus::toast::{self, ToastOptions};

use crate::components::auth_kit_15::parts::code_check::{CodeCheckField, use_code_check};
use crate::components::auth_kit_15::parts::done_step::DoneStep;
use crate::components::auth_kit_15::parts::preview_note::PreviewNote;
use crate::components::auth_kit_15::parts::resend_action::ResendAction;
use crate::components::auth_kit_15::parts::step_action::StepAction;
use crate::components::auth_kit_15::parts::timing::use_after;
use crate::components::recipes::FOCUS_RING;
use crate::components::auth_card::{
    AuthCard, AuthHead, AuthMark, ErrorPresence, StepSwap, SubmitButton,
};
use crate::components::field::{Field, FieldLabel};
use crate::components::input::Input;
use crate::components::spinner::Spinner;

const PREVIEW_CODE: &str = "246810";

const PREVIEW_BACKUP: &str = "4k7m-x2pd";

const KEY_MS: u64 = 2600;

const CHOICE: &str = "hover:bg-foreground/5 flex w-full items-center gap-3 rounded-lg px-3 py-2.5 text-start transition-colors duration-150";

const CHOICE_TILE: &str = "bg-foreground/[0.05] text-muted-foreground flex size-8 shrink-0 items-center justify-center rounded-md [&>svg]:size-4";

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Way {
    App,
    Text,
    SecurityKey,
    Backup,
}

const WAYS: [Way; 4] = [Way::App, Way::Text, Way::SecurityKey, Way::Backup];

#[derive(Clone, Copy, PartialEq, Eq)]
enum Step {
    Challenge(Way),
    Choosing,
    Done,
}

impl Way {
    fn icon(self) -> Icon {
        match self {
            Way::App => SmartphoneIcon,
            Way::Text => MessageSquareTextIcon,
            Way::SecurityKey => KeyIcon,
            Way::Backup => FileTextIcon,
        }
    }

    fn name(self) -> &'static str {
        match self {
            Way::App => "Authenticator app",
            Way::Text => "Text message",
            Way::SecurityKey => "Security key",
            Way::Backup => "Backup code",
        }
    }

    fn detail(self) -> &'static str {
        match self {
            Way::App => "The code your app shows now",
            Way::Text => "To the phone ending in 48",
            Way::SecurityKey => "Plug it in and touch it",
            Way::Backup => "One of the ten you saved",
        }
    }

    fn title(self) -> &'static str {
        match self {
            Way::App => "Enter the code from your app",
            Way::Text => "Enter the code we texted",
            Way::SecurityKey => "Touch your security key",
            Way::Backup => "Enter a backup code",
        }
    }

    fn lead(self) -> &'static str {
        match self {
            Way::App => "Open your authenticator app and look for Halden.",
            Way::Text => "It went to the phone number ending in 48.",
            Way::SecurityKey => "Plug it in, then touch it when it blinks.",
            Way::Backup => "It works once, then cross it off your list.",
        }
    }
}

fn key_of(step: Step) -> &'static str {
    match step {
        Step::Challenge(Way::App) => "app",
        Step::Challenge(Way::Text) => "text",
        Step::Challenge(Way::SecurityKey) => "security-key",
        Step::Challenge(Way::Backup) => "backup",
        Step::Choosing => "choosing",
        Step::Done => "done",
    }
}

fn plain_code_of(text: &str) -> String {
    let kept = text.chars().filter(char::is_ascii_alphanumeric);
    kept.collect::<String>().to_ascii_lowercase()
}

fn backup_problem_of(text: &str) -> Option<String> {
    let typed = plain_code_of(text);
    if typed.is_empty() {
        return Some("Enter one of your backup codes".to_string());
    }
    let expected = plain_code_of(PREVIEW_BACKUP);
    if typed != expected {
        return Some("That backup code is unknown or already used".to_string());
    }
    None
}

#[component]
fn ChoiceRow(way: Way, on_pick: EventHandler<Way>) -> Element {
    let glyph = way.icon()(IconProps::default());
    rsx! {
        li {
            button {
                r#type: "button",
                class: cn(&[CHOICE, FOCUS_RING]),
                onclick: move |_| on_pick.call(way),
                span { "aria-hidden": "true", class: CHOICE_TILE, {glyph} }
                span { class: "flex min-w-0 flex-1 flex-col",
                    span { class: "text-[13px] font-medium", "{way.name()}" }
                    span { class: "text-muted-foreground text-xs", "{way.detail()}" }
                }
                ChevronRightIcon { class: "text-muted-foreground size-4 shrink-0" }
            }
        }
    }
}

#[component]
fn WayHead(way: Way) -> Element {
    let glyph = way.icon()(IconProps::default());
    rsx! {
        AuthHead {
            mark: rsx! {
                AuthMark { {glyph} }
            },
            title: way.title(),
            "{way.lead()}"
        }
    }
}

#[component]
pub fn AuthKit15() -> Element {
    let mut step = use_signal(|| Step::Challenge(Way::App));
    let mut has_moved = use_signal(|| false);
    let mut backup = use_signal(String::new);
    let mut backup_error = use_signal(|| None::<String>);
    let check = use_code_check(PREVIEW_CODE, move || step.set(Step::Done));
    use_after(
        move || step() == Step::Challenge(Way::SecurityKey),
        KEY_MS,
        move || step.set(Step::Done),
    );

    let pick = move |way: Way| {
        check.reset();
        backup.set(String::new());
        backup_error.set(None);
        has_moved.set(true);
        step.set(Step::Challenge(way));
    };
    let choose = move |_: ()| step.set(Step::Choosing);
    let start_over = move |_: ()| {
        check.reset();
        step.set(Step::Challenge(Way::App));
    };
    let submit_code = move |event: FormEvent| {
        event.prevent_default();
        check.submit();
    };
    let change_backup = move |text: String| {
        backup.set(text);
        backup_error.set(None);
    };
    let submit_backup = move |event: FormEvent| {
        event.prevent_default();
        let problem = backup_problem_of(&backup.peek());
        let is_right = problem.is_none();
        backup_error.set(problem);
        if is_right {
            step.set(Step::Done);
        }
    };
    let resend = move |_: ()| {
        check.reset();
        toast::success("Another text would be on its way", ToastOptions::new());
    };

    let current = step();
    let shown_step = match current {
        Step::Challenge(Way::SecurityKey) => rsx! {
            WayHead { way: Way::SecurityKey }
            p {
                role: "status",
                class: "text-muted-foreground flex items-center justify-center gap-2 text-[13px]",
                Spinner { label: "Waiting" }
                "Waiting for your key"
            }
            StepAction { is_quiet: true, on_action: choose, "Try another way" }
        },
        Step::Challenge(Way::Backup) => rsx! {
            WayHead { way: Way::Backup }
            form {
                novalidate: true,
                onsubmit: submit_backup,
                class: "flex flex-col gap-4",
                Field { invalid: backup_error.read().is_some(), class: "gap-0",
                    FieldLabel { class: "mb-1.5", "Backup code" }
                    Input {
                        value: backup(),
                        on_value_change: change_backup,
                        autocomplete: "one-time-code",
                        autocapitalize: "none",
                        "spellcheck": "false",
                        placeholder: "xxxx-xxxx",
                        class: "font-mono",
                    }
                    ErrorPresence { error: backup_error() }
                }
                SubmitButton {
                    label: "Use this code",
                    working_label: "Checking",
                    is_working: false,
                }
                StepAction { is_quiet: true, on_action: choose, "Try another way" }
            }
            PreviewNote { text: "The backup code this preview accepts is", secret: PREVIEW_BACKUP }
        },
        Step::Challenge(way) => rsx! {
            WayHead { way }
            form {
                novalidate: true,
                onsubmit: submit_code,
                class: "flex flex-col gap-4",
                CodeCheckField { check, label: "Six digit code", auto_focus: *has_moved.peek() }
                SubmitButton {
                    label: "Continue",
                    working_label: "Checking",
                    is_working: check.is_checking(),
                }
                if way == Way::Text {
                    ResendAction { label: "Text me again", on_resend: resend }
                }
                StepAction { is_quiet: true, on_action: choose, "Try another way" }
            }
            PreviewNote { text: "The code this preview accepts is", secret: PREVIEW_CODE }
        },
        Step::Choosing => rsx! {
            AuthHead { title: "Choose another way", "Any one of these finishes the sign in." }
            ul { class: "-mx-3 flex flex-col gap-0.5",
                for way in WAYS {
                    ChoiceRow { key: "{way:?}", way, on_pick: pick }
                }
            }
        },
        Step::Done => rsx! {
            DoneStep {
                title: "You are in",
                action: "Run the check again",
                on_action: start_over,
                "Both steps passed. We will not ask again on this device for thirty days."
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
