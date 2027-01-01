use gpui::{ClickEvent, Role};
use ndekoui_gpui::clipboard::write_text;
use ndekoui_gpui::drawing::{Drawing, Roots};
use ndekoui_gpui::icons::{CopyIcon, DownloadIcon, LifeBuoyIcon, PrinterIcon, RefreshCwIcon};
use ndekoui_gpui::prelude::*;
use ndekoui_gpui::toast;
use ndekoui_gpui::toast::ToastOptions;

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
    spawn(async move {
        let has_copied = write_text(sheet_of(set)).await;
        if has_copied {
            toast::success("Codes copied", ToastOptions::new());
            return;
        }
        toast::error("Your browser refused the copy", ToastOptions::new());
    });
}

struct CodeGrid {
    key: Key,
    set: usize,
}

component!(CodeGrid);

impl CodeGrid {
    #[track_caller]
    pub fn new() -> Self {
        Self {
            key: Key::here(),
            set: 0,
        }
    }

    pub fn set(mut self, set: usize) -> Self {
        self.set = set;
        self
    }
}

impl RenderOnce for CodeGrid {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self { set, .. } = self;

        div()
            .look(
                Look::new()
                    .bg(theme().foreground.opacity(0.03))
                    .grid()
                    .grid_cols(2)
                    .gap_x_4()
                    .gap_y_2()
                    .rounded(theme().radius_lg)
                    .px_4()
                    .py_4()
                    .text_center()
                    .font_family(MONO)
                    .text_size(px(13.0)),
            )
            .role(Role::List)
            .aria_label("Backup codes")
            .children(
                CODE_SETS[set]
                    .into_iter()
                    .map(|code| div().id(code).child(code)),
            )
    }
}

pub struct AuthKit14 {
    key: Key,
}

component!(AuthKit14);
ndekoui_gpui::default_new!(AuthKit14);

#[allow(dead_code)]
impl AuthKit14 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for AuthKit14 {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let checkbox_id = use_id(window, cx);
        let step = use_signal(window, cx, || Step::Codes);
        let set = use_signal(window, cx, || 0_usize);
        let is_saved = use_signal(window, cx, || false);
        let open_codes = {
            let step = step.clone();
            move |_: ()| step.set(Step::Codes)
        };
        let ask_replace = {
            let step = step.clone();
            move |_: ()| step.set(Step::Replacing)
        };
        let replace = {
            let is_saved = is_saved.clone();
            let set = set.clone();
            let step = step.clone();
            move |_: ClickEvent| {
                let next = next_set_of(*set.peek());
                set.set(next);
                is_saved.set(false);
                step.set(Step::Codes);
                toast::success(
                    "Ten new codes, the old ones no longer work",
                    ToastOptions::new(),
                );
            }
        };

        let current = step();
        let shown_set = set();
        let shown_step = Drawing::new({
            let current = current.clone();
            move || {
                match current {
                Step::Codes => {
                    Roots::new()
                        .child(
                            AuthHead::new()
                                .mark(
                                    AuthMark::new()
                                        .child(LifeBuoyIcon::new())
                                        .into_any_element(),
                                )
                                .title("Save your backup codes")
                                .child(
                                    "One of these signs you in when your phone is lost. Each code works once.",
                                ),
                        )
                        .child(CodeGrid::new().set(shown_set))
                        .child(
                            div()
                                .look(Look::new().grid().grid_cols(3).gap_2())
                                .child(
                                    Button::new()
                                        .r#type("button")
                                        .variant(ButtonVariant::Outline)
                                        .on_click({
                                            let shown_set = shown_set.clone();
                                            move |_| copy_codes(shown_set)
                                        })
                                        .child(CopyIcon::new())
                                        .child("Copy"),
                                )
                                .child(
                                    Button::new()
                                        .look(Look::new().px_2())
                                        .r#type("button")
                                        .variant(ButtonVariant::Outline)
                                        .on_click({
                                            let shown_set = shown_set.clone();
                                            move |_| download_sheet(FILE_NAME, &sheet_of(shown_set))
                                        })
                                        .child(DownloadIcon::new())
                                        .child("Download"),
                                )
                                .child(
                                    Button::new()
                                        .r#type("button")
                                        .variant(ButtonVariant::Outline)
                                        .on_click({
                                            let shown_set = shown_set.clone();
                                            move |_| print_sheet(&sheet_of(shown_set))
                                        })
                                        .child(PrinterIcon::new())
                                        .child("Print"),
                                ),
                        )
                        .child(
                            div()
                                .look(Look::new().flex().items_start().gap_2p5())
                                .child(
                                    Checkbox::new()
                                        .look(Look::new().mt_0p5())
                                        .id(checkbox_id.clone())
                                        .checked(is_saved())
                                        .on_checked_change({
                                            let is_saved = is_saved.clone();
                                            move |next: bool| is_saved.set(next)
                                        }),
                                )
                                .child(
                                    Label::new()
                                        .look(
                                            Look::new()
                                                .text_size(px(13.0))
                                                .font_weight(FontWeight::NORMAL),
                                        )
                                        .r#for(checkbox_id.clone())
                                        .child(
                                            "I keep these codes somewhere other than this device",
                                        ),
                                ),
                        )
                        .child(
                            div()
                                .look(Look::new().flex().flex_col().gap_2())
                                .child(
                                    Button::new()
                                        .look(Look::new().w_full())
                                        .r#type("button")
                                        .size(ButtonSize::Lg)
                                        .disabled(!is_saved())
                                        .on_click({
                                            let step = step.clone();
                                            move |_| step.set(Step::Done)
                                        })
                                        .child("Finish"),
                                )
                                .child(
                                    StepAction::new()
                                        .is_quiet(true)
                                        .on_action(ask_replace.clone())
                                        .child(RefreshCwIcon::new())
                                        .child("Replace these codes"),
                                ),
                        )
                        .into_any_element()
                }
                Step::Replacing => {
                    Roots::new()
                        .child(
                            AuthHead::new()
                                .title("Replace all ten codes")
                                .child(
                                    "The codes you saved or printed stop working right away.",
                                ),
                        )
                        .child(
                            div()
                                .look(Look::new().flex().flex_col().gap_2())
                                .child(
                                    Button::new()
                                        .look(Look::new().w_full().rounded(theme().radius_md))
                                        .r#type("button")
                                        .variant(ButtonVariant::Destructive)
                                        .size(ButtonSize::Lg)
                                        .on_click(replace.clone())
                                        .child("Replace codes"),
                                )
                                .child(
                                    StepAction::new()
                                        .is_quiet(true)
                                        .on_action(open_codes.clone())
                                        .child("Keep the current ones"),
                                ),
                        )
                        .into_any_element()
                }
                Step::Done => {
                    DoneStep::new()
                        .title("Backup codes saved")
                        .action("See the codes again")
                        .on_action(open_codes.clone())
                        .child("We tell you when only two are left.")
                        .into_any_element()
                }
            }
            }
        });

        AuthCard::new().child(
            StepSwap::new()
                .step_key(key_of(current))
                .content(move || shown_step.clone()),
        )
    }
}
