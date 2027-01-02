use gpui::Role;
use ndekoui_gpui::control::prevent_default;
use ndekoui_gpui::drawing::{Drawing, RenderRoots, Roots, roots};
use ndekoui_gpui::icons::{DownloadIcon, PrinterIcon};
use ndekoui_gpui::prelude::*;
use ndekoui_gpui::text_field::FormEvent;
use ndekoui_gpui::{control, html};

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

struct ScanStage {
    key: Key,
    on_confirmed: EventHandler<()>,
}

roots!(ScanStage);

impl ScanStage {
    #[track_caller]
    pub fn new() -> Self {
        Self {
            key: Key::here(),
            on_confirmed: Callback::new(|_| {}),
        }
    }

    pub fn on_confirmed(mut self, on_confirmed: impl Fn(()) + 'static) -> Self {
        self.on_confirmed = Callback::new(on_confirmed);
        self
    }
}

impl RenderRoots for ScanStage {
    fn render_roots(self, window: &mut Window, cx: &mut App) -> Roots {
        let Self { on_confirmed, .. } = self;

        let code = use_signal(window, cx, String::new);
        let code_error = use_signal(window, cx, || None::<String>);
        let is_checking = use_signal(window, cx, || false);

        use_delay(window, cx, is_checking, CHECK_MS, {
            let code = code.clone();
            let code_error = code_error.clone();
            let is_checking = is_checking.clone();
            move || {
                is_checking.set(false);
                let problem = code_problem_of(&code.peek(), PREVIEW_CODE);
                let is_right = problem.is_none();
                code_error.set(problem);
                if is_right {
                    on_confirmed.call(());
                }
            }
        });

        let check = {
            let is_checking = is_checking.clone();
            move || {
                if is_checking() {
                    return;
                }
                is_checking.set(true);
            }
        };

        Roots::new()
            .child(
                div()
                    .look(
                        Look::new()
                            .flex()
                            .flex_col()
                            .items_center()
                            .gap_4()
                            .sm(|look| look.flex_row().items_start()),
                    )
                    .child(
                        QrCode::new()
                            .value(SETUP_LINK)
                            .label(format!("Setup code for {SETUP_KEY}")),
                    )
                    .child(
                        div()
                            .look(Look::new().flex().w_full().min_w_0().flex_col().gap_2())
                            .child(
                                div()
                                    .look(
                                        Look::new()
                                            .text_size(px(13.0))
                                            .font_weight(FontWeight::MEDIUM),
                                    )
                                    .child("No camera?"),
                            )
                            .child(
                                div()
                                    .look(
                                        Look::new()
                                            .text_color(theme().muted_foreground)
                                            .text_xs()
                                            .line_height(rems(1.0)),
                                    )
                                    .child(
                                        "Type this key into the app instead. Spaces do not matter.",
                                    ),
                            )
                            .child(
                                div()
                                    .look(
                                        Look::new()
                                            .bg(theme().foreground.opacity(0.04))
                                            .flex()
                                            .items_center()
                                            .justify_between()
                                            .gap_2()
                                            .rounded(theme().radius_lg)
                                            .py_1p5()
                                            .pr_2()
                                            .pl_3(),
                                    )
                                    .child(
                                        div()
                                            .look(
                                                Look::new()
                                                    .text_size(px(13.0))
                                                    .font_weight(FontWeight::MEDIUM),
                                            )
                                            .child(SETUP_KEY),
                                    )
                                    .child(
                                        CopyButton::new()
                                            .text(SETUP_KEY)
                                            .label("Copy the setup key"),
                                    ),
                            ),
                    ),
            )
            .child(control::form(
                {
                    let check = check.clone();
                    move |_: FormEvent| {
                        prevent_default();
                        check();
                    }
                },
                div()
                    .look(Look::new().flex().flex_col().gap_4())
                    .child(
                        CodeField::new(code, code_error)
                            .label("Code from the app")
                            .read_only(is_checking())
                            .on_complete(move |_| check()),
                    )
                    .child(
                        PreviewNote::new()
                            .text("In this preview the app shows")
                            .secret(PREVIEW_CODE),
                    )
                    .child(
                        SubmitButton::new()
                            .label("Turn on two-step sign-in")
                            .working_label("Checking the code")
                            .is_working(is_checking()),
                    ),
            ))
    }
}

struct CodesStage {
    key: Key,
    on_done: EventHandler<()>,
}

roots!(CodesStage);

impl CodesStage {
    #[track_caller]
    pub fn new() -> Self {
        Self {
            key: Key::here(),
            on_done: Callback::new(|_| {}),
        }
    }

    pub fn on_done(mut self, on_done: impl Fn(()) + 'static) -> Self {
        self.on_done = Callback::new(on_done);
        self
    }
}

impl RenderRoots for CodesStage {
    fn render_roots(self, window: &mut Window, cx: &mut App) -> Roots {
        let Self { on_done, .. } = self;

        let is_saved = use_signal(window, cx, || false);
        let sheet = RECOVERY_CODES.join("\n");
        let printed = sheet.clone();
        let downloaded = sheet.clone();
        Roots::new()
            .child(
                div()
                    .look(
                        Look::new()
                            .bg(theme().foreground.opacity(0.04))
                            .grid()
                            .grid_cols(2)
                            .gap_x_6()
                            .gap_y_2()
                            .rounded(theme().radius_lg)
                            .p_4()
                            .text_size(px(13.0))
                            .font_weight(FontWeight::MEDIUM)
                            .tabular(),
                    )
                    .role(Role::List)
                    .aria_label("Recovery codes")
                    .children(
                        RECOVERY_CODES
                            .into_iter()
                            .map(|code| div().id(code).child(code)),
                    ),
            )
            .child(
                div()
                    .look(Look::new().flex().flex_wrap().items_center().gap_2())
                    .child(
                        Button::new()
                            .variant(ButtonVariant::Outline)
                            .on_click(move |_| download_sheet(SHEET_NAME, &downloaded))
                            .child(DownloadIcon::new())
                            .child("Download"),
                    )
                    .child(
                        Button::new()
                            .variant(ButtonVariant::Outline)
                            .on_click(move |_| print_sheet(&printed))
                            .child(PrinterIcon::new())
                            .child("Print"),
                    )
                    .child(CopyButton::new().text(sheet).label("Copy all codes")),
            )
            .child(
                html::label()
                    .look(
                        Look::new()
                            .flex()
                            .w_fit()
                            .cursor_pointer()
                            .items_center()
                            .gap_2()
                            .text_size(px(13.0)),
                    )
                    .child(Checkbox::new().checked(is_saved()).on_checked_change({
                        let is_saved = is_saved.clone();
                        move |next: bool| is_saved.set(next)
                    }))
                    .child("I keep these codes somewhere safe"),
            )
            .child(
                Button::new()
                    .look(Look::new().w_full())
                    .size(ButtonSize::Lg)
                    .disabled(!is_saved())
                    .on_click(move |_| on_done.call(()))
                    .child("Finish"),
            )
    }
}

pub struct SetupDialog {
    key: Key,
    is_open: Signal<bool>,
    stage: Signal<Stage>,
    on_confirmed: EventHandler<()>,
}

component!(SetupDialog);

#[allow(dead_code)]
impl SetupDialog {
    #[track_caller]
    pub fn new(is_open: Signal<bool>, stage: Signal<Stage>) -> Self {
        Self {
            key: Key::here(),
            is_open,
            stage,
            on_confirmed: Callback::new(|_| {}),
        }
    }

    pub fn on_confirmed(mut self, on_confirmed: impl Fn(()) + 'static) -> Self {
        self.on_confirmed = Callback::new(on_confirmed);
        self
    }
}

impl RenderOnce for SetupDialog {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self {
            is_open,
            stage,
            on_confirmed,
            ..
        } = self;

        let current = stage();
        let confirm = move |_| {
            on_confirmed.call(());
            stage.set(Stage::Codes);
        };
        let shown_stage = Drawing::new({
            let current = current.clone();
            let is_open = is_open.clone();
            move || match current {
                Stage::Scan => ScanStage::new()
                    .on_confirmed(confirm.clone())
                    .into_any_element(),
                Stage::Codes => CodesStage::new()
                    .on_done({
                        let is_open = is_open.clone();
                        move |_| is_open.set(false)
                    })
                    .into_any_element(),
            }
        });
        Dialog::new()
            .open(is_open())
            .on_open_change(move |next: bool| is_open.set(next))
            .child(
                DialogContent::new()
                    .look(Look::new().max_w(rems(28.0)))
                    .child(
                        DialogHeader::new()
                            .child(DialogTitle::new().child(current.title()))
                            .child(DialogDescription::new().child(current.line())),
                    )
                    .child(
                        div().look(Look::new().relative()).child(
                            StepSwap::new()
                                .step_key(current.key())
                                .content(move || shown_stage.clone()),
                        ),
                    ),
            )
    }
}
