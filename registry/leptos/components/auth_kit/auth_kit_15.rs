use leptos::ev;
use leptos::prelude::*;
use ndekoui_leptos::cn;
use ndekoui_leptos::icons::{
    ChevronRightIcon, FileTextIcon, Icon, IconProps, KeyIcon, MessageSquareTextIcon, SmartphoneIcon,
};
use ndekoui_leptos::toast::{self, ToastOptions};

use crate::components::auth_kit::parts::code_check::{CodeCheckField, use_code_check};
use crate::components::auth_kit::parts::done_step::DoneStep;
use crate::components::auth_kit::parts::preview_note::PreviewNote;
use crate::components::auth_kit::parts::resend_action::ResendAction;
use crate::components::auth_kit::parts::step_action::StepAction;
use crate::components::auth_kit::parts::timing::use_after;
use crate::components::lib::recipes::FOCUS_RING;
use crate::components::ui::auth_card::{
    AuthCard, AuthHead, AuthMark, ErrorPresence, StepSwap, SubmitButton,
};
use crate::components::ui::field::{Field, FieldLabel};
use crate::components::ui::input::Input;
use crate::components::ui::spinner::Spinner;

const PREVIEW_CODE: &str = "246810";

const PREVIEW_BACKUP: &str = "4k7m-x2pd";

const KEY_MS: u64 = 2600;

const CHOICE: &str = "hover:bg-foreground/5 flex w-full items-center gap-3 rounded-lg px-3 py-2.5 text-start transition-colors duration-150";

const CHOICE_TILE: &str = "bg-foreground/[0.05] text-muted-foreground flex size-8 shrink-0 items-center justify-center rounded-md [&>svg]:size-4";

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Way {
    App,
    Text,
    SecurityKey,
    Backup,
}

const WAYS: [Way; 4] = [Way::App, Way::Text, Way::SecurityKey, Way::Backup];

#[derive(Clone, Copy, PartialEq, Eq)]
enum Step {
    Challenge(Way),
    Choosing,
    Done,
}

impl Way {
    fn icon(self) -> Icon {
        match self {
            Way::App => SmartphoneIcon,
            Way::Text => MessageSquareTextIcon,
            Way::SecurityKey => KeyIcon,
            Way::Backup => FileTextIcon,
        }
    }

    fn name(self) -> &'static str {
        match self {
            Way::App => "Authenticator app",
            Way::Text => "Text message",
            Way::SecurityKey => "Security key",
            Way::Backup => "Backup code",
        }
    }

    fn detail(self) -> &'static str {
        match self {
            Way::App => "The code your app shows now",
            Way::Text => "To the phone ending in 48",
            Way::SecurityKey => "Plug it in and touch it",
            Way::Backup => "One of the ten you saved",
        }
    }

    fn title(self) -> &'static str {
        match self {
            Way::App => "Enter the code from your app",
            Way::Text => "Enter the code we texted",
            Way::SecurityKey => "Touch your security key",
            Way::Backup => "Enter a backup code",
        }
    }

    fn lead(self) -> &'static str {
        match self {
            Way::App => "Open your authenticator app and look for Halden.",
            Way::Text => "It went to the phone number ending in 48.",
            Way::SecurityKey => "Plug it in, then touch it when it blinks.",
            Way::Backup => "It works once, then cross it off your list.",
        }
    }
}

fn key_of(step: Step) -> &'static str {
    match step {
        Step::Challenge(Way::App) => "app",
        Step::Challenge(Way::Text) => "text",
        Step::Challenge(Way::SecurityKey) => "security-key",
        Step::Challenge(Way::Backup) => "backup",
        Step::Choosing => "choosing",
        Step::Done => "done",
    }
}

fn plain_code_of(text: &str) -> String {
    let kept = text.chars().filter(char::is_ascii_alphanumeric);
    kept.collect::<String>().to_ascii_lowercase()
}

fn backup_problem_of(text: &str) -> Option<String> {
    let typed = plain_code_of(text);
    if typed.is_empty() {
        return Some("Enter one of your backup codes".to_string());
    }
    let expected = plain_code_of(PREVIEW_BACKUP);
    if typed != expected {
        return Some("That backup code is unknown or already used".to_string());
    }
    None
}

#[component]
fn ChoiceRow(way: Way, on_pick: Callback<Way>) -> impl IntoView {
    let glyph = way.icon()(IconProps::builder().build());
    view! {
        <li>
            <button
                type="button"
                class=cn(&[CHOICE, FOCUS_RING])
                on:click=move |_| on_pick.run(way)
            >
                <span aria-hidden="true" class=CHOICE_TILE>
                    {glyph}
                </span>
                <span class="flex min-w-0 flex-1 flex-col">
                    <span class="text-[13px] font-medium">{way.name()}</span>
                    <span class="text-muted-foreground text-xs">{way.detail()}</span>
                </span>
                <ChevronRightIcon class="text-muted-foreground size-4 shrink-0" />
            </button>
        </li>
    }
}

#[component]
fn WayHead(way: Way) -> impl IntoView {
    let mark = move || {
        let glyph = way.icon()(IconProps::builder().build());
        view! { <AuthMark>{glyph}</AuthMark> }
    };
    view! {
        <AuthHead mark=mark title=way.title()>
            {way.lead()}
        </AuthHead>
    }
}

#[component]
pub fn AuthKit15() -> impl IntoView {
    let step = RwSignal::new(Step::Challenge(Way::App));
    let has_moved = RwSignal::new(false);
    let backup = RwSignal::new(String::new());
    let backup_error = RwSignal::new(None::<String>);
    let check = use_code_check(PREVIEW_CODE, move || step.set(Step::Done));
    use_after(
        move || step.get() == Step::Challenge(Way::SecurityKey),
        KEY_MS,
        move || step.set(Step::Done),
    );

    let pick = Callback::new(move |way: Way| {
        check.reset();
        backup.set(String::new());
        backup_error.set(None);
        has_moved.set(true);
        step.set(Step::Challenge(way));
    });
    let choose = move |_: ()| step.set(Step::Choosing);
    let start_over = move |_: ()| {
        check.reset();
        step.set(Step::Challenge(Way::App));
    };
    let submit_code = move |event: ev::SubmitEvent| {
        event.prevent_default();
        check.submit();
    };
    let change_backup = move |text: String| {
        backup.set(text);
        backup_error.set(None);
    };
    let submit_backup = move |event: ev::SubmitEvent| {
        event.prevent_default();
        let problem = backup.with_untracked(|backup| backup_problem_of(backup));
        let is_right = problem.is_none();
        backup_error.set(problem);
        if is_right {
            step.set(Step::Done);
        }
    };
    let resend = move |_: ()| {
        check.reset();
        toast::success("Another text would be on its way", ToastOptions::new());
    };

    let has_backup_error = Signal::derive(move || backup_error.with(Option::is_some));
    let key_step = move || {
        view! {
            <WayHead way=Way::SecurityKey />
            <p
                role="status"
                class="text-muted-foreground flex items-center justify-center gap-2 text-[13px]"
            >
                <Spinner label="Waiting" />
                "Waiting for your key"
            </p>
            <StepAction is_quiet=true on_action=choose>
                "Try another way"
            </StepAction>
        }
        .into_any()
    };
    let backup_step = move || {
        view! {
            <WayHead way=Way::Backup />
            <form novalidate=true on:submit=submit_backup class="flex flex-col gap-4">
                <Field invalid=has_backup_error class="gap-0">
                    <FieldLabel class="mb-1.5">"Backup code"</FieldLabel>
                    <Input
                        value=backup
                        on_value_change=change_backup
                        attr:autocomplete="one-time-code"
                        attr:autocapitalize="none"
                        attr:spellcheck="false"
                        attr:placeholder="xxxx-xxxx"
                        class="font-mono"
                    />
                    <ErrorPresence error=backup_error />
                </Field>
                <SubmitButton label="Use this code" working_label="Checking" is_working=false />
                <StepAction is_quiet=true on_action=choose>
                    "Try another way"
                </StepAction>
            </form>
            <PreviewNote text="The backup code this preview accepts is" secret=PREVIEW_BACKUP />
        }
        .into_any()
    };
    let code_step = move |way: Way| {
        let is_text = way == Way::Text;
        let resend_action =
            is_text.then(|| view! { <ResendAction label="Text me again" on_resend=resend /> });
        view! {
            <WayHead way=way />
            <form novalidate=true on:submit=submit_code class="flex flex-col gap-4">
                <CodeCheckField
                    check=check
                    label="Six digit code"
                    auto_focus=has_moved.get_untracked()
                />
                <SubmitButton
                    label="Continue"
                    working_label="Checking"
                    is_working=Signal::derive(move || check.is_checking())
                />
                {resend_action}
                <StepAction is_quiet=true on_action=choose>
                    "Try another way"
                </StepAction>
            </form>
            <PreviewNote text="The code this preview accepts is" secret=PREVIEW_CODE />
        }
        .into_any()
    };
    let choosing_step = move || {
        let choices = WAYS
            .into_iter()
            .map(|way| view! { <ChoiceRow way=way on_pick=pick /> });
        view! {
            <AuthHead title="Choose another way">
                "Any one of these finishes the sign in."
            </AuthHead>
            <ul class="-mx-3 flex flex-col gap-0.5">{choices.collect_view()}</ul>
        }
        .into_any()
    };
    let done_step = move || {
        view! {
            <DoneStep title="You are in" action="Run the check again" on_action=start_over>
                "Both steps passed. We will not ask again on this device for thirty days."
            </DoneStep>
        }
        .into_any()
    };
    let shown_step = move || match step.get() {
        Step::Challenge(Way::SecurityKey) => key_step(),
        Step::Challenge(Way::Backup) => backup_step(),
        Step::Challenge(way) => code_step(way),
        Step::Choosing => choosing_step(),
        Step::Done => done_step(),
    };
    let step_key = Signal::derive(move || key_of(step.get()));

    view! {
        <AuthCard>
            <StepSwap step_key=step_key>{shown_step}</StepSwap>
        </AuthCard>
    }
}
