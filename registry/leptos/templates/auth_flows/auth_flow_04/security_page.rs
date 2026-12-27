use leptos::ev;
use leptos::prelude::*;
use ndekoui_leptos::icons::{ClockIcon, LockIcon, MailIcon, ShieldCheckIcon};
use ndekoui_leptos::toast::{self, ToastOptions};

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
fn PasswordForm(console: Console, #[prop(into)] on_close: Callback<()>) -> impl IntoView {
    let current = RwSignal::new(String::new());
    let next = RwSignal::new(String::new());
    let current_error = RwSignal::new(None::<String>);
    let next_error = RwSignal::new(None::<String>);
    let is_saving = RwSignal::new(false);

    use_delay(is_saving, WORK_MS, move || {
        is_saving.set(false);
        console.change_password();
        toast::success("Password changed", ToastOptions::new());
        on_close.run(());
    });

    let save = move |event: ev::SubmitEvent| {
        event.prevent_default();
        let is_busy = is_saving.get_untracked();
        if is_busy {
            return;
        }
        let current_problem = current.with_untracked(|password| current_problem_of(password));
        let next_problem = next.with_untracked(|password| password_problem_of(password));
        let has_problem = current_problem.is_some() || next_problem.is_some();
        current_error.set(current_problem);
        next_error.set(next_problem);
        if has_problem {
            focus_problem();
            return;
        }
        is_saving.set(true);
    };

    view! {
        <form novalidate=true on:submit=save class="flex flex-col gap-4">
            <PasswordField
                label="Current password"
                value=current
                error=current_error
                read_only=is_saving
                takes_focus=true
            />
            <PreviewNote
                text="The current password in this preview is"
                secret=PREVIEW_PASSWORD
            />
            <PasswordField
                label="New password"
                autocomplete="new-password"
                value=next
                error=next_error
                read_only=is_saving
            />
            <RuleList password=next />
            <div class="flex flex-wrap justify-end gap-2">
                <Button
                    r#type="button"
                    variant=ButtonVariant::Ghost
                    size=ButtonSize::Lg
                    disabled=is_saving
                    on_click=move |_: ev::MouseEvent| on_close.run(())
                >
                    "Keep the old one"
                </Button>
                <SubmitButton
                    label="Change password"
                    working_label="Changing"
                    is_working=is_saving
                    class="w-auto"
                />
            </div>
        </form>
    }
}

#[component]
pub fn SecurityPage(console: Console) -> impl IntoView {
    let is_changing = RwSignal::new(false);
    let two_step_line =
        Signal::derive(move || two_step_line_of(console.is_two_step.get()).to_string());
    let change_two_step = move |next: bool| {
        if next {
            console.set_two_step(true);
            return;
        }
        console.ask_about(Ask::TwoStepOff);
    };
    let close_form = move |_: ()| {
        is_changing.set(false);
        focus_title();
    };
    let password_form = move || {
        is_changing.get().then(|| {
            view! {
                <Panel>
                    <PasswordForm console=console on_close=close_form />
                </Panel>
            }
        })
    };
    view! {
        <RowPanel label="Security settings">
            <PanelRow
                lead=move || {
                    view! {
                        <RowMark>
                            <LockIcon class="size-4" />
                        </RowMark>
                    }
                }
                title="Password"
                line="At least ten characters."
            >
                <Button
                    variant=ButtonVariant::Outline
                    disabled=is_changing
                    on_click=move |_: ev::MouseEvent| is_changing.set(true)
                >
                    "Change password"
                </Button>
            </PanelRow>
            <PanelRow
                lead=move || {
                    view! {
                        <RowMark>
                            <ShieldCheckIcon class="size-4" />
                        </RowMark>
                    }
                }
                title="Two-step sign-in"
                line=two_step_line
            >
                <Switch
                    attr:aria-label="Two-step sign-in"
                    checked=console.is_two_step
                    on_checked_change=change_two_step
                />
            </PanelRow>
            <PanelRow
                lead=move || {
                    view! {
                        <RowMark>
                            <MailIcon class="size-4" />
                        </RowMark>
                    }
                }
                title="Sign-in emails"
                line="We write to you when a new device signs in."
            >
                <Switch
                    attr:aria-label="Sign-in emails"
                    checked=console.has_alerts
                    on_checked_change=move |next: bool| console.set_alerts(next)
                />
            </PanelRow>
            <PanelRow
                lead=move || {
                    view! {
                        <RowMark>
                            <ClockIcon class="size-4" />
                        </RowMark>
                    }
                }
                title="Stay signed in for"
                line="After that, each device asks again."
            >
                <div class="w-36 shrink-0">
                    <ChoiceSelect
                        label="Stay signed in for"
                        options=&SESSION_LENGTHS
                        value=console.session_length
                        on_change=move |next: String| console.set_session_length(next)
                    />
                </div>
            </PanelRow>
        </RowPanel>
        <Fold open=is_changing>
            {password_form}
        </Fold>
    }
}
