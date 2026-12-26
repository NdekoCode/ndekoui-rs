use dioxus::prelude::*;
use ndekoui_dioxus::icons::{DownloadIcon, PrinterIcon};

use crate::components::ui::auth_card::{StepSwap, SubmitButton};
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::components::ui::checkbox::Checkbox;
use crate::components::ui::copy_button::CopyButton;
use crate::components::ui::dialog::{
    Dialog, DialogContent, DialogDescription, DialogHeader, DialogTitle,
};
use crate::components::ui::qr_code::QrCode;

use super::code_field::{CodeField, code_problem_of};
use super::code_sheet::{download_sheet, print_sheet};
use super::data::{
    CHECK_MS, PREVIEW_CODE, RECOVERY_CODES, SETUP_KEY, SETUP_LINK, SHEET_NAME, Stage,
};
use super::parts::{PreviewNote, use_delay};

#[component]
fn ScanStage(on_confirmed: EventHandler<()>) -> Element {
    let code = use_signal(String::new);
    let mut code_error = use_signal(|| None::<String>);
    let mut is_checking = use_signal(|| false);

    use_delay(is_checking, CHECK_MS, move || {
        is_checking.set(false);
        let problem = code_problem_of(&code.peek(), PREVIEW_CODE);
        let is_right = problem.is_none();
        code_error.set(problem);
        if is_right {
            on_confirmed.call(());
        }
    });

    let mut check = move || {
        if is_checking() {
            return;
        }
        is_checking.set(true);
    };

    rsx! {
        div { class: "flex flex-col items-center gap-4 sm:flex-row sm:items-start",
            QrCode { value: SETUP_LINK, label: "Setup code for {SETUP_KEY}" }
            div { class: "flex w-full min-w-0 flex-col gap-2",
                p { class: "text-[13px] font-medium", "No camera?" }
                p { class: "text-muted-foreground text-xs text-pretty",
                    "Type this key into the app instead. Spaces do not matter."
                }
                div { class: "bg-foreground/[0.04] flex items-center justify-between gap-2 rounded-lg py-1.5 pr-2 pl-3",
                    span { class: "text-[13px] font-medium break-words", "{SETUP_KEY}" }
                    CopyButton { text: SETUP_KEY, label: "Copy the setup key" }
                }
            }
        }
        form {
            novalidate: true,
            onsubmit: move |event: FormEvent| {
                event.prevent_default();
                check();
            },
            class: "flex flex-col gap-4",
            CodeField {
                label: "Code from the app",
                value: code,
                error: code_error,
                read_only: is_checking(),
                on_complete: move |_| check(),
            }
            PreviewNote { text: "In this preview the app shows", secret: PREVIEW_CODE }
            SubmitButton {
                label: "Turn on two-step sign-in",
                working_label: "Checking the code",
                is_working: is_checking(),
            }
        }
    }
}

#[component]
fn CodesStage(on_done: EventHandler<()>) -> Element {
    let mut is_saved = use_signal(|| false);
    let sheet = RECOVERY_CODES.join("\n");
    let printed = sheet.clone();
    let downloaded = sheet.clone();
    rsx! {
        ul { aria_label: "Recovery codes", class: "bg-foreground/[0.04] grid grid-cols-2 gap-x-6 gap-y-2 rounded-lg p-4 text-[13px] font-medium tabular-nums",
            for code in RECOVERY_CODES {
                li { key: "{code}", "{code}" }
            }
        }
        div { class: "flex flex-wrap items-center gap-2",
            Button {
                variant: ButtonVariant::Outline,
                onclick: move |_| download_sheet(SHEET_NAME, &downloaded),
                DownloadIcon {}
                "Download"
            }
            Button {
                variant: ButtonVariant::Outline,
                onclick: move |_| print_sheet(&printed),
                PrinterIcon {}
                "Print"
            }
            CopyButton { text: sheet, label: "Copy all codes" }
        }
        label { class: "flex w-fit cursor-pointer items-center gap-2 text-[13px]",
            Checkbox {
                checked: is_saved(),
                on_checked_change: move |next: bool| is_saved.set(next),
            }
            "I keep these codes somewhere safe"
        }
        Button {
            size: ButtonSize::Lg,
            class: "w-full",
            disabled: !is_saved(),
            onclick: move |_| on_done.call(()),
            "Finish"
        }
    }
}

#[component]
pub fn SetupDialog(
    mut is_open: Signal<bool>,
    mut stage: Signal<Stage>,
    on_confirmed: EventHandler<()>,
) -> Element {
    let current = stage();
    let confirm = move |_| {
        on_confirmed.call(());
        stage.set(Stage::Codes);
    };
    let shown_stage = match current {
        Stage::Scan => rsx! {
            ScanStage { on_confirmed: confirm }
        },
        Stage::Codes => rsx! {
            CodesStage { on_done: move |_| is_open.set(false) }
        },
    };
    rsx! {
        Dialog { open: is_open(), on_open_change: move |next: bool| is_open.set(next),
            DialogContent { class: "max-w-md",
                DialogHeader {
                    DialogTitle { "{current.title()}" }
                    DialogDescription { "{current.line()}" }
                }
                div { class: "relative",
                    StepSwap { step_key: current.key(), {shown_stage} }
                }
            }
        }
    }
}
