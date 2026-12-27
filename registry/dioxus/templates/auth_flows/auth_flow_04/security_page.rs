use dioxus::prelude::*;
use ndekoui_dioxus::icons::{ClockIcon, LockIcon, MailIcon, ShieldCheckIcon};
use ndekoui_dioxus::toast::{self, ToastOptions};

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

#[component]
fn PasswordForm(console: Console, on_close: EventHandler<()>) -> Element {
    let current = use_signal(String::new);
    let next = use_signal(String::new);
    let mut current_error = use_signal(|| None::<String>);
    let mut next_error = use_signal(|| None::<String>);
    let mut is_saving = use_signal(|| false);

    use_delay(is_saving, WORK_MS, move || {
        is_saving.set(false);
        console.change_password();
        toast::success("Password changed", ToastOptions::new());
        on_close.call(());
    });

    let save = move |event: FormEvent| {
        event.prevent_default();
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
    };

    rsx! {
        form { novalidate: true, onsubmit: save, class: "flex flex-col gap-4",
            PasswordField {
                label: "Current password",
                value: current,
                error: current_error,
                read_only: is_saving(),
                takes_focus: true,
            }
            PreviewNote { text: "The current password in this preview is", secret: PREVIEW_PASSWORD }
            PasswordField {
                label: "New password",
                autocomplete: "new-password",
                value: next,
                error: next_error,
                read_only: is_saving(),
            }
            RuleList { password: next }
            div { class: "flex flex-wrap justify-end gap-2",
                Button {
                    r#type: "button",
                    variant: ButtonVariant::Ghost,
                    size: ButtonSize::Lg,
                    disabled: is_saving(),
                    onclick: move |_| on_close.call(()),
                    "Keep the old one"
                }
                SubmitButton {
                    label: "Change password",
                    working_label: "Changing",
                    is_working: is_saving(),
                    class: "w-auto",
                }
            }
        }
    }
}

#[component]
pub fn SecurityPage(console: Console) -> Element {
    let mut is_changing = use_signal(|| false);
    let is_two_step = console.is_two_step.cloned();
    let change_two_step = move |next: bool| {
        if next {
            console.set_two_step(true);
            return;
        }
        console.ask_about(Ask::TwoStepOff);
    };
    let close_form = move |()| {
        is_changing.set(false);
        focus_title();
    };
    rsx! {
        RowPanel { label: "Security settings",
            PanelRow {
                lead: rsx! {
                    RowMark {
                        LockIcon { class: "size-4" }
                    }
                },
                title: "Password",
                line: "At least ten characters.",
                Button {
                    variant: ButtonVariant::Outline,
                    disabled: is_changing(),
                    onclick: move |_| is_changing.set(true),
                    "Change password"
                }
            }
            PanelRow {
                lead: rsx! {
                    RowMark {
                        ShieldCheckIcon { class: "size-4" }
                    }
                },
                title: "Two-step sign-in",
                line: two_step_line_of(is_two_step),
                Switch {
                    aria_label: "Two-step sign-in",
                    checked: is_two_step,
                    on_checked_change: change_two_step,
                }
            }
            PanelRow {
                lead: rsx! {
                    RowMark {
                        MailIcon { class: "size-4" }
                    }
                },
                title: "Sign-in emails",
                line: "We write to you when a new device signs in.",
                Switch {
                    aria_label: "Sign-in emails",
                    checked: console.has_alerts.cloned(),
                    on_checked_change: move |next: bool| console.set_alerts(next),
                }
            }
            PanelRow {
                lead: rsx! {
                    RowMark {
                        ClockIcon { class: "size-4" }
                    }
                },
                title: "Stay signed in for",
                line: "After that, each device asks again.",
                div { class: "w-36 shrink-0",
                    ChoiceSelect {
                        label: "Stay signed in for",
                        options: &SESSION_LENGTHS,
                        value: console.session_length.cloned(),
                        on_change: move |next: String| console.set_session_length(next),
                    }
                }
            }
        }
        Fold { open: is_changing(),
            if is_changing() {
                Panel {
                    PasswordForm { console, on_close: close_form }
                }
            }
        }
    }
}
