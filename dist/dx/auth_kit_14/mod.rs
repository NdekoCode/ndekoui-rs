use dioxus::prelude::*;
use ndekoui_dioxus::clipboard::write_text;
use ndekoui_dioxus::icons::{CopyIcon, DownloadIcon, LifeBuoyIcon, PrinterIcon, RefreshCwIcon};
use ndekoui_dioxus::toast::{self, ToastOptions};
use ndekoui_dioxus::use_id;

use crate::components::auth_kit_14::parts::code_sheet::{download_sheet, print_sheet};
use crate::components::auth_kit_14::parts::done_step::DoneStep;
use crate::components::auth_kit_14::parts::step_action::StepAction;
use crate::components::auth_card::{AuthCard, AuthHead, AuthMark, StepSwap};
use crate::components::button::{Button, ButtonSize, ButtonVariant};
use crate::components::checkbox::Checkbox;
use crate::components::label::Label;

const FILE_NAME: &str = "halden-backup-codes.txt";

const SHEET_TITLE: &str = "Halden backup codes. Each one works once.";

const CODE_SETS: [[&str; 10]; 2] = [
    [
        "4k7m-x2pd",
        "9tqr-h5wn",
        "c3vb-8jfz",
        "m6ya-2rkt",
        "w8dn-q4hc",
        "7pzx-v9me",
        "f2jt-6kbs",
        "h5gw-n3yr",
        "r9cq-7xtd",
        "b4sm-z8vp",
    ],
    [
        "t6wn-3qkz",
        "x9fd-m7rb",
        "2hvc-p4sy",
        "j8kt-w5gn",
        "q3zm-c6xd",
        "5byr-9thf",
        "n7pw-k2vj",
        "g4sx-r8mq",
        "d9ct-b3wz",
        "v2hf-y6np",
    ],
];

#[derive(Clone, Copy, PartialEq, Eq)]
enum Step {
    Codes,
    Replacing,
    Done,
}

fn key_of(step: Step) -> &'static str {
    match step {
        Step::Codes => "codes",
        Step::Replacing => "replacing",
        Step::Done => "done",
    }
}

fn sheet_of(set: usize) -> String {
    let codes = CODE_SETS[set].join("\n");
    format!("{SHEET_TITLE}\n\n{codes}\n")
}

fn next_set_of(set: usize) -> usize {
    (set + 1) % CODE_SETS.len()
}

fn copy_codes(set: usize) {
    spawn(async move {
        let has_copied = write_text(sheet_of(set)).await;
        if has_copied {
            toast::success("Codes copied", ToastOptions::new());
            return;
        }
        toast::error("Your browser refused the copy", ToastOptions::new());
    });
}

#[component]
fn CodeGrid(set: usize) -> Element {
    rsx! {
        ol {
            "aria-label": "Backup codes",
            class: "bg-foreground/[0.03] grid grid-cols-2 gap-x-4 gap-y-2 rounded-lg px-4 py-4 text-center font-mono text-[13px]",
            for code in CODE_SETS[set] {
                li { key: "{code}", "{code}" }
            }
        }
    }
}

#[component]
pub fn AuthKit14() -> Element {
    let checkbox_id = use_id();
    let mut step = use_signal(|| Step::Codes);
    let mut set = use_signal(|| 0_usize);
    let mut is_saved = use_signal(|| false);
    let open_codes = move |_: ()| step.set(Step::Codes);
    let ask_replace = move |_: ()| step.set(Step::Replacing);
    let replace = move |_: MouseEvent| {
        let next = next_set_of(*set.peek());
        set.set(next);
        is_saved.set(false);
        step.set(Step::Codes);
        toast::success(
            "Ten new codes, the old ones no longer work",
            ToastOptions::new(),
        );
    };

    let current = step();
    let shown_set = set();
    let shown_step = match current {
        Step::Codes => rsx! {
            AuthHead {
                mark: rsx! {
                    AuthMark {
                        LifeBuoyIcon {}
                    }
                },
                title: "Save your backup codes",
                "One of these signs you in when your phone is lost. Each code works once."
            }
            CodeGrid { set: shown_set }
            div { class: "grid grid-cols-3 gap-2",
                Button {
                    r#type: "button",
                    variant: ButtonVariant::Outline,
                    onclick: move |_| copy_codes(shown_set),
                    CopyIcon {}
                    "Copy"
                }
                Button {
                    r#type: "button",
                    variant: ButtonVariant::Outline,
                    class: "px-2",
                    onclick: move |_| download_sheet(FILE_NAME, &sheet_of(shown_set)),
                    DownloadIcon {}
                    "Download"
                }
                Button {
                    r#type: "button",
                    variant: ButtonVariant::Outline,
                    onclick: move |_| print_sheet(&sheet_of(shown_set)),
                    PrinterIcon {}
                    "Print"
                }
            }
            div { class: "flex items-start gap-2.5",
                Checkbox {
                    id: checkbox_id.clone(),
                    checked: is_saved(),
                    on_checked_change: move |next: bool| is_saved.set(next),
                    class: "mt-0.5",
                }
                Label { r#for: "{checkbox_id}", class: "text-[13px] font-normal text-pretty",
                    "I keep these codes somewhere other than this device"
                }
            }
            div { class: "flex flex-col gap-2",
                Button {
                    r#type: "button",
                    size: ButtonSize::Lg,
                    class: "w-full",
                    disabled: !is_saved(),
                    onclick: move |_| step.set(Step::Done),
                    "Finish"
                }
                StepAction { is_quiet: true, on_action: ask_replace,
                    RefreshCwIcon {}
                    "Replace these codes"
                }
            }
        },
        Step::Replacing => rsx! {
            AuthHead {
                title: "Replace all ten codes",
                "The codes you saved or printed stop working right away."
            }
            div { class: "flex flex-col gap-2",
                Button {
                    r#type: "button",
                    variant: ButtonVariant::Destructive,
                    size: ButtonSize::Lg,
                    class: "w-full rounded-md",
                    onclick: replace,
                    "Replace codes"
                }
                StepAction { is_quiet: true, on_action: open_codes, "Keep the current ones" }
            }
        },
        Step::Done => rsx! {
            DoneStep {
                title: "Backup codes saved",
                action: "See the codes again",
                on_action: open_codes,
                "We tell you when only two are left."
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
