use leptos::ev;
use leptos::prelude::*;
use leptos::task::spawn_local;
use ndekoui_leptos::clipboard::write_text;
use ndekoui_leptos::icons::{CopyIcon, DownloadIcon, LifeBuoyIcon, PrinterIcon, RefreshCwIcon};
use ndekoui_leptos::toast::{self, ToastOptions};
use ndekoui_leptos::use_id;

use crate::components::auth_kit::parts::code_sheet::{download_sheet, print_sheet};
use crate::components::auth_kit::parts::done_step::DoneStep;
use crate::components::auth_kit::parts::step_action::StepAction;
use crate::components::ui::auth_card::{AuthCard, AuthHead, AuthMark, StepSwap};
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::components::ui::checkbox::Checkbox;
use crate::components::ui::label::Label;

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
    spawn_local(async move {
        let sheet = sheet_of(set);
        let has_copied = write_text(&sheet).await;
        if has_copied {
            toast::success("Codes copied", ToastOptions::new());
            return;
        }
        toast::error("Your browser refused the copy", ToastOptions::new());
    });
}

#[component]
fn CodeGrid(set: RwSignal<usize>) -> impl IntoView {
    let codes = move || {
        let codes = CODE_SETS[set.get()].into_iter();
        codes.map(|code| view! { <li>{code}</li> }).collect_view()
    };
    view! {
        <ol
            aria-label="Backup codes"
            class="bg-foreground/[0.03] grid grid-cols-2 gap-x-4 gap-y-2 rounded-lg px-4 py-4 text-center font-mono text-[13px]"
        >
            {codes}
        </ol>
    }
}

#[component]
pub fn AuthKit14() -> impl IntoView {
    let checkbox_id = StoredValue::new(use_id());
    let step = RwSignal::new(Step::Codes);
    let set = RwSignal::new(0_usize);
    let is_saved = RwSignal::new(false);
    let open_codes = move |_: ()| step.set(Step::Codes);
    let ask_replace = move |_: ()| step.set(Step::Replacing);
    let replace = move |_: ev::MouseEvent| {
        let next = next_set_of(set.get_untracked());
        set.set(next);
        is_saved.set(false);
        step.set(Step::Codes);
        toast::success(
            "Ten new codes, the old ones no longer work",
            ToastOptions::new(),
        );
    };
    let copy = move |_: ev::MouseEvent| copy_codes(set.get_untracked());
    let download = move |_: ev::MouseEvent| {
        let sheet = sheet_of(set.get_untracked());
        download_sheet(FILE_NAME, &sheet);
    };
    let print = move |_: ev::MouseEvent| {
        let sheet = sheet_of(set.get_untracked());
        print_sheet(&sheet);
    };

    let is_unsaved = Signal::derive(move || !is_saved.get());
    let codes_step = move || {
        view! {
            <AuthHead
                mark=|| view! { <AuthMark><LifeBuoyIcon /></AuthMark> }
                title="Save your backup codes"
            >
                "One of these signs you in when your phone is lost. Each code works once."
            </AuthHead>
            <CodeGrid set=set />
            <div class="grid grid-cols-3 gap-2">
                <Button r#type="button" variant=ButtonVariant::Outline on_click=copy>
                    <CopyIcon />
                    "Copy"
                </Button>
                <Button
                    r#type="button"
                    variant=ButtonVariant::Outline
                    class="px-2"
                    on_click=download
                >
                    <DownloadIcon />
                    "Download"
                </Button>
                <Button r#type="button" variant=ButtonVariant::Outline on_click=print>
                    <PrinterIcon />
                    "Print"
                </Button>
            </div>
            <div class="flex items-start gap-2.5">
                <Checkbox
                    id=checkbox_id.get_value()
                    checked=is_saved
                    on_checked_change=move |next: bool| is_saved.set(next)
                    class="mt-0.5"
                />
                <Label
                    attr:r#for=checkbox_id.get_value()
                    class="text-[13px] font-normal text-pretty"
                >
                    "I keep these codes somewhere other than this device"
                </Label>
            </div>
            <div class="flex flex-col gap-2">
                <Button
                    r#type="button"
                    size=ButtonSize::Lg
                    class="w-full"
                    disabled=is_unsaved
                    on_click=move |_: ev::MouseEvent| step.set(Step::Done)
                >
                    "Finish"
                </Button>
                <StepAction is_quiet=true on_action=ask_replace>
                    <RefreshCwIcon />
                    "Replace these codes"
                </StepAction>
            </div>
        }
        .into_any()
    };
    let replacing_step = move || {
        view! {
            <AuthHead title="Replace all ten codes">
                "The codes you saved or printed stop working right away."
            </AuthHead>
            <div class="flex flex-col gap-2">
                <Button
                    r#type="button"
                    variant=ButtonVariant::Destructive
                    size=ButtonSize::Lg
                    class="w-full rounded-md"
                    on_click=replace
                >
                    "Replace codes"
                </Button>
                <StepAction is_quiet=true on_action=open_codes>
                    "Keep the current ones"
                </StepAction>
            </div>
        }
        .into_any()
    };
    let done_step = move || {
        view! {
            <DoneStep
                title="Backup codes saved"
                action="See the codes again"
                on_action=open_codes
            >
                "We tell you when only two are left."
            </DoneStep>
        }
        .into_any()
    };
    let shown_step = move || match step.get() {
        Step::Codes => codes_step(),
        Step::Replacing => replacing_step(),
        Step::Done => done_step(),
    };
    let step_key = Signal::derive(move || key_of(step.get()));

    view! {
        <AuthCard>
            <StepSwap step_key=step_key>{shown_step}</StepSwap>
        </AuthCard>
    }
}
