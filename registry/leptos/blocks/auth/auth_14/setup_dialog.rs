use leptos::ev;
use leptos::prelude::*;
use ndekoui_leptos::icons::{DownloadIcon, PrinterIcon};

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
fn ScanStage(#[prop(into)] on_confirmed: Callback<()>) -> impl IntoView {
    let code = RwSignal::new(String::new());
    let code_error = RwSignal::new(None::<String>);
    let is_checking = RwSignal::new(false);

    use_delay(is_checking, CHECK_MS, move || {
        is_checking.set(false);
        let problem = code.with_untracked(|code| code_problem_of(code, PREVIEW_CODE));
        let is_right = problem.is_none();
        code_error.set(problem);
        if is_right {
            on_confirmed.run(());
        }
    });

    let check = move || {
        if is_checking.get_untracked() {
            return;
        }
        is_checking.set(true);
    };
    let submit = move |event: ev::SubmitEvent| {
        event.prevent_default();
        check();
    };

    view! {
        <div class="flex flex-col items-center gap-4 sm:flex-row sm:items-start">
            <QrCode value=SETUP_LINK label=format!("Setup code for {SETUP_KEY}") />
            <div class="flex w-full min-w-0 flex-col gap-2">
                <p class="text-[13px] font-medium">"No camera?"</p>
                <p class="text-muted-foreground text-xs text-pretty">
                    "Type this key into the app instead. Spaces do not matter."
                </p>
                <div class="bg-foreground/[0.04] flex items-center justify-between gap-2 rounded-lg py-1.5 pr-2 pl-3">
                    <span class="text-[13px] font-medium break-words">{SETUP_KEY}</span>
                    <CopyButton text=SETUP_KEY label="Copy the setup key" />
                </div>
            </div>
        </div>
        <form novalidate=true on:submit=submit class="flex flex-col gap-4">
            <CodeField
                label="Code from the app"
                value=code
                error=code_error
                read_only=is_checking
                on_complete=move |_: ()| check()
            />
            <PreviewNote text="In this preview the app shows" secret=PREVIEW_CODE />
            <SubmitButton
                label="Turn on two-step sign-in"
                working_label="Checking the code"
                is_working=is_checking
            />
        </form>
    }
}

#[component]
fn CodesStage(#[prop(into)] on_done: Callback<()>) -> impl IntoView {
    let is_saved = RwSignal::new(false);
    let is_unsaved = Signal::derive(move || !is_saved.get());
    let sheet = RECOVERY_CODES.join("\n");
    let printed = sheet.clone();
    let downloaded = sheet.clone();
    let codes = RECOVERY_CODES.map(|code| view! { <li>{code}</li> });
    view! {
        <ul
            aria-label="Recovery codes"
            class="bg-foreground/[0.04] grid grid-cols-2 gap-x-6 gap-y-2 rounded-lg p-4 text-[13px] font-medium tabular-nums"
        >
            {codes.collect_view()}
        </ul>
        <div class="flex flex-wrap items-center gap-2">
            <Button
                variant=ButtonVariant::Outline
                on_click=move |_: ev::MouseEvent| download_sheet(SHEET_NAME, &downloaded)
            >
                <DownloadIcon />
                "Download"
            </Button>
            <Button
                variant=ButtonVariant::Outline
                on_click=move |_: ev::MouseEvent| print_sheet(&printed)
            >
                <PrinterIcon />
                "Print"
            </Button>
            <CopyButton text=sheet label="Copy all codes" />
        </div>
        <label class="flex w-fit cursor-pointer items-center gap-2 text-[13px]">
            <Checkbox checked=is_saved on_checked_change=move |next: bool| is_saved.set(next) />
            "I keep these codes somewhere safe"
        </label>
        <Button
            size=ButtonSize::Lg
            class="w-full"
            disabled=is_unsaved
            on_click=move |_: ev::MouseEvent| on_done.run(())
        >
            "Finish"
        </Button>
    }
}

#[component]
pub fn SetupDialog(
    is_open: RwSignal<bool>,
    stage: RwSignal<Stage>,
    #[prop(into)] on_confirmed: Callback<()>,
) -> impl IntoView {
    let confirm = move |_: ()| {
        on_confirmed.run(());
        stage.set(Stage::Codes);
    };
    let step_key = Signal::derive(move || stage.get().key());
    let shown_stage = move || match stage.get() {
        Stage::Scan => view! { <ScanStage on_confirmed=confirm /> }.into_any(),
        Stage::Codes => view! { <CodesStage on_done=move |_: ()| is_open.set(false) /> }.into_any(),
    };
    view! {
        <Dialog open=is_open on_open_change=move |next: bool| is_open.set(next)>
            <DialogContent class="max-w-md">
                <DialogHeader>
                    <DialogTitle>{move || stage.get().title()}</DialogTitle>
                    <DialogDescription>{move || stage.get().line()}</DialogDescription>
                </DialogHeader>
                <div class="relative">
                    <StepSwap step_key=step_key>{shown_stage}</StepSwap>
                </div>
            </DialogContent>
        </Dialog>
    }
}
