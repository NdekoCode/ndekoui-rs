use leptos::ev;
use leptos::prelude::*;
use ndekoui_leptos::icons::{BoxIcon, ClockIcon, HistoryIcon};
use ndekoui_leptos::use_id;

use crate::components::auth_kit::parts::account_chip::AccountChip;
use crate::components::auth_kit::parts::password_field::PasswordField;
use crate::components::auth_kit::parts::preview_note::PreviewNote;
use crate::components::auth_kit::parts::timing::use_after;
use crate::components::ui::auth_card::{AuthHead, SubmitButton};
use crate::components::ui::button::{Button, ButtonVariant};
use crate::components::ui::field::Field;
use crate::components::ui::inline_sheet::{InlineSheet, InlineSheetCloser, InlineSheetSide};
use crate::components::ui::label::Label;
use crate::components::ui::live_region::LiveRegion;
use crate::components::ui::status_orb::{StatusOrb, StatusOrbTone};
use crate::components::ui::textarea::Textarea;

const WORK_MS: u64 = 1000;

const FIRST_DRAFT: &str = "The clinic moves to Mountain Road in March. Patients keep their file number, and the night line stays open during the move.";

const STAGE: &str = "bg-background hairline-ring ring-border relative flex min-h-[34rem] w-full min-w-0 max-w-4xl flex-col overflow-hidden rounded-xl";

#[derive(Clone, Copy, PartialEq, Eq)]
enum Session {
    Expired,
    Working,
    Restored,
}

fn password_problem_of(password: &str) -> Option<String> {
    if password.is_empty() {
        return Some("Enter your password".to_string());
    }
    None
}

fn message_of(session: Session) -> &'static str {
    match session {
        Session::Expired => "Your session expired. Sign in to continue.",
        Session::Working => "Signing in",
        Session::Restored => "Signed in again. Your draft is still here.",
    }
}

#[component]
pub fn AuthKit20() -> impl IntoView {
    let draft_id = StoredValue::new(use_id());
    let session = RwSignal::new(Session::Expired);
    let draft = RwSignal::new(FIRST_DRAFT.to_string());
    let password = RwSignal::new(String::new());
    let error = RwSignal::new(None::<String>);
    let round = RwSignal::new(0_u32);
    let is_working = Memo::new(move |_| session.get() == Session::Working);
    let is_restored = Memo::new(move |_| session.get() == Session::Restored);
    let is_locked = Signal::derive(move || !is_restored.get());
    let finish = move || session.set(Session::Restored);
    use_after(move || session.get() == Session::Working, WORK_MS, finish);

    let change_password = Callback::new(move |text: String| {
        password.set(text);
        error.set(None);
    });
    let submit = move |event: ev::SubmitEvent| {
        event.prevent_default();
        let problem = password.with_untracked(|password| password_problem_of(password));
        let is_ready = problem.is_none();
        error.set(problem);
        if is_ready {
            session.set(Session::Working);
        }
    };
    let expire = move |_: ev::MouseEvent| {
        password.set(String::new());
        round.update(|round| *round += 1);
        session.set(Session::Expired);
    };

    let message = Signal::derive(move || message_of(session.get()));
    let password_field = move || {
        let is_later_round = round.get() > 0;
        view! {
            <PasswordField
                label="Password"
                value=password
                error=error
                autocomplete="current-password"
                read_only=is_working
                auto_focus=is_later_round
                on_value_change=change_password
            />
        }
    };
    view! {
        <div class=STAGE>
            <header class="border-border flex h-14 shrink-0 items-center justify-between gap-3 border-b px-4">
                <span class="flex items-center gap-2 text-sm font-semibold">
                    <BoxIcon class="size-4" />
                    "Halden"
                </span>
                <Button
                    r#type="button"
                    variant=ButtonVariant::Outline
                    disabled=is_locked
                    on_click=expire
                >
                    <ClockIcon />
                    "Expire again"
                </Button>
            </header>
            <div inert=move || is_locked.get() class="mx-auto flex w-full max-w-xl flex-1 flex-col gap-4 p-4 sm:py-8">
                <h2 class="text-lg font-semibold">"Note to patients"</h2>
                <Field class="gap-0">
                    <Label attr:r#for=draft_id.get_value() class="mb-1.5">
                        "Draft"
                    </Label>
                    <Textarea
                        attr:id=draft_id.get_value()
                        value=draft
                        on_value_change=move |text: String| draft.set(text)
                        class="min-h-40"
                    />
                </Field>
                <Show when=move || is_restored.get()>
                    <p class="text-muted-foreground flex items-center gap-2 text-[13px] transition-opacity duration-200 starting:opacity-0">
                        <HistoryIcon class="size-4 shrink-0" />
                        "Everything you typed before the session ended is still here."
                    </p>
                </Show>
            </div>
            <InlineSheet
                side=InlineSheetSide::Center
                is_open=is_locked
                on_close=Callback::new(|_: ()| {})
                label="Your session expired"
                close_label="Sign in to continue"
                closer=InlineSheetCloser::None
                panel_class="max-w-sm"
            >
                <div class="flex flex-col gap-5 p-6">
                    <AuthHead
                        mark=|| {
                            view! {
                                <StatusOrb
                                    tone=StatusOrbTone::Warning
                                    glyph=|| view! { <ClockIcon /> }
                                />
                            }
                        }
                        title="Your session expired"
                    >
                        "You were away for a while. Sign in and carry on where you stopped."
                    </AuthHead>
                    <AccountChip name="Dr. Lena Okafor" email="lena.okafor@halden.example" />
                    <form novalidate=true on:submit=submit class="flex flex-col gap-4">
                        {password_field}
                        <SubmitButton
                            label="Sign back in"
                            working_label="Signing in"
                            is_working=is_working
                        />
                    </form>
                    <PreviewNote text="This preview accepts any password." />
                </div>
            </InlineSheet>
            <LiveRegion message=message />
        </div>
    }
}
