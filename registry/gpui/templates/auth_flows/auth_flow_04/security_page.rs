use ndekoui_gpui::control::prevent_default;
use ndekoui_gpui::drawing::{RenderRoots, Roots, roots};
use ndekoui_gpui::icons::{ClockIcon, LockIcon, MailIcon, ShieldCheckIcon};
use ndekoui_gpui::prelude::*;
use ndekoui_gpui::text_field::FormEvent;
use ndekoui_gpui::toast::ToastOptions;
use ndekoui_gpui::{control, toast};

use crate::components::ui::auth_card::SubmitButton;
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::components::ui::chat_motion::Fold;
use crate::components::ui::switch::Switch;

use super::choice_select::ChoiceSelect;
use super::console::Console;
use super::data::{Ask, PREVIEW_PASSWORD, SESSION_LENGTHS, WORK_MS};
use super::panel::{Panel, PanelRow, RowMark, RowPanel};
use super::parts::{PreviewNote, focus_problem, focus_title, use_delay};
use super::password_field::{PasswordField, RuleList};
use super::rules::password_problem_of;

fn current_problem_of(password: &str) -> Option<String> {
    if password.is_empty() {
        return Some("Enter your current password".to_string());
    }
    let is_right = password == PREVIEW_PASSWORD;
    (!is_right).then(|| "This is not your current password".to_string())
}

fn two_step_line_of(is_on: bool) -> &'static str {
    if is_on {
        return "New devices also need a code from your phone.";
    }
    "Only your password protects this account."
}

struct PasswordForm {
    key: Key,
    console: Console,
    on_close: EventHandler<()>,
}

component!(PasswordForm);

impl PasswordForm {
    #[track_caller]
    pub fn new(console: Console) -> Self {
        Self {
            key: Key::here(),
            console,
            on_close: Callback::new(|_| {}),
        }
    }

    pub fn on_close(mut self, on_close: impl Fn(()) + 'static) -> Self {
        self.on_close = Callback::new(on_close);
        self
    }
}

impl RenderOnce for PasswordForm {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            console, on_close, ..
        } = self;

        let current = use_signal(window, cx, String::new);
        let next = use_signal(window, cx, String::new);
        let current_error = use_signal(window, cx, || None::<String>);
        let next_error = use_signal(window, cx, || None::<String>);
        let is_saving = use_signal(window, cx, || false);

        use_delay(window, cx, is_saving, WORK_MS, {
            let is_saving = is_saving.clone();
            let on_close = on_close.clone();
            move || {
                is_saving.set(false);
                console.change_password();
                toast::success("Password changed", ToastOptions::new());
                on_close.call(());
            }
        });

        let save = {
            let current = current.clone();
            let current_error = current_error.clone();
            let is_saving = is_saving.clone();
            let next = next.clone();
            let next_error = next_error.clone();
            move |_: FormEvent| {
                prevent_default();
                let is_busy = *is_saving.peek();
                if is_busy {
                    return;
                }
                let current_problem = current_problem_of(&current.peek());
                let next_problem = password_problem_of(&next.peek());
                let has_problem = current_problem.is_some() || next_problem.is_some();
                current_error.set(current_problem);
                next_error.set(next_problem);
                if has_problem {
                    focus_problem();
                    return;
                }
                is_saving.set(true);
            }
        };

        control::form(
            save,
            div()
                .look(Look::new().flex().flex_col().gap_4())
                .child(
                    PasswordField::new(current, current_error)
                        .label("Current password")
                        .read_only(is_saving())
                        .takes_focus(true),
                )
                .child(
                    PreviewNote::new()
                        .text("The current password in this preview is")
                        .secret(PREVIEW_PASSWORD),
                )
                .child(
                    PasswordField::new(next, next_error)
                        .label("New password")
                        .autocomplete("new-password")
                        .read_only(is_saving()),
                )
                .children(RuleList::new(next).roots(window, cx))
                .child(
                    div()
                        .look(Look::new().flex().flex_wrap().justify_end().gap_2())
                        .child(
                            Button::new()
                                .r#type("button")
                                .variant(ButtonVariant::Ghost)
                                .size(ButtonSize::Lg)
                                .disabled(is_saving())
                                .on_click(move |_| on_close.call(()))
                                .child("Keep the old one"),
                        )
                        .child(
                            SubmitButton::new()
                                .look(Look::new().w_auto())
                                .label("Change password")
                                .working_label("Changing")
                                .is_working(is_saving()),
                        ),
                ),
        )
    }
}

pub struct SecurityPage {
    key: Key,
    console: Console,
}

roots!(SecurityPage);

#[allow(dead_code)]
impl SecurityPage {
    #[track_caller]
    pub fn new(console: Console) -> Self {
        Self {
            key: Key::here(),
            console,
        }
    }
}

impl RenderRoots for SecurityPage {
    fn render_roots(self, window: &mut Window, cx: &mut App) -> Roots {
        let Self { console, .. } = self;

        let is_changing = use_signal(window, cx, || false);
        let is_two_step = console.is_two_step.cloned();
        let change_two_step = {
            let console = console.clone();
            move |next: bool| {
                if next {
                    console.set_two_step(true);
                    return;
                }
                console.ask_about(Ask::TwoStepOff);
            }
        };
        let close_form = {
            let is_changing = is_changing.clone();
            move |()| {
                is_changing.set(false);
                focus_title();
            }
        };
        Roots::new()
            .child(
                RowPanel::new()
                    .label("Security settings")
                    .child(
                        PanelRow::new()
                            .lead(
                                RowMark::new()
                                    .child(LockIcon::new().look(Look::new().size_4()))
                                    .into_any_element(),
                            )
                            .title("Password")
                            .line("At least ten characters.")
                            .child(
                                Button::new()
                                    .variant(ButtonVariant::Outline)
                                    .disabled(is_changing())
                                    .on_click({
                                        let is_changing = is_changing.clone();
                                        move |_| is_changing.set(true)
                                    })
                                    .child("Change password"),
                            ),
                    )
                    .child(
                        PanelRow::new()
                            .lead(
                                RowMark::new()
                                    .child(ShieldCheckIcon::new().look(Look::new().size_4()))
                                    .into_any_element(),
                            )
                            .title("Two-step sign-in")
                            .line(two_step_line_of(is_two_step))
                            .child(
                                Switch::new()
                                    .aria_label("Two-step sign-in")
                                    .checked(is_two_step)
                                    .on_checked_change(change_two_step),
                            ),
                    )
                    .child(
                        PanelRow::new()
                            .lead(
                                RowMark::new()
                                    .child(MailIcon::new().look(Look::new().size_4()))
                                    .into_any_element(),
                            )
                            .title("Sign-in emails")
                            .line("We write to you when a new device signs in.")
                            .child(
                                Switch::new()
                                    .aria_label("Sign-in emails")
                                    .checked(console.has_alerts.cloned())
                                    .on_checked_change({
                                        let console = console.clone();
                                        move |next: bool| console.set_alerts(next)
                                    }),
                            ),
                    )
                    .child(
                        PanelRow::new()
                            .lead(
                                RowMark::new()
                                    .child(ClockIcon::new().look(Look::new().size_4()))
                                    .into_any_element(),
                            )
                            .title("Stay signed in for")
                            .line("After that, each device asks again.")
                            .child(
                                div().look(Look::new().w(rems(9.0)).flex_shrink_0()).child(
                                    ChoiceSelect::new(&SESSION_LENGTHS)
                                        .label("Stay signed in for")
                                        .value(console.session_length.cloned())
                                        .on_change({
                                            let console = console.clone();
                                            move |next: String| console.set_session_length(next)
                                        }),
                                ),
                            ),
                    ),
            )
            .child(
                Fold::new()
                    .open(is_changing())
                    .when(is_changing(), |parent| {
                        parent.child(
                            Panel::new().child(PasswordForm::new(console).on_close(close_form)),
                        )
                    }),
            )
    }
}
