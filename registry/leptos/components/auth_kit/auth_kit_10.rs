use leptos::ev;
use leptos::prelude::*;
use ndekoui_leptos::icons::{LockIcon, ShieldCheckIcon};
use ndekoui_leptos::use_id;

use crate::components::auth_kit::parts::account_chip::AccountChip;
use crate::components::auth_kit::parts::done_step::DoneStep;
use crate::components::auth_kit::parts::step_action::StepAction;
use crate::components::auth_kit::parts::timing::use_after;
use crate::components::ui::auth_card::{AuthCard, AuthHead, StepSwap, SubmitButton};
use crate::components::ui::button::{Button, ButtonSize};
use crate::components::ui::company_mark::{CompanyMark, CompanyMarkSize};
use crate::components::ui::field::Field;
use crate::components::ui::label::Label;
use crate::components::ui::textarea::Textarea;

const REDIRECT_MS: u64 = 1600;

const ORGANIZATION: &str = "Fernhollow";

const EMAIL: &str = "joel.banza@fernhollow.example";

const METHODS: [Method; 3] = [
    Method {
        name: "Fernhollow single sign-on",
        is_allowed: true,
    },
    Method {
        name: "Password",
        is_allowed: false,
    },
    Method {
        name: "Email code",
        is_allowed: false,
    },
];

struct Method {
    name: &'static str,
    is_allowed: bool,
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Step {
    Notice,
    Redirecting,
    Asking,
    Asked,
    Done,
}

fn key_of(step: Step) -> &'static str {
    match step {
        Step::Notice | Step::Redirecting => "notice",
        Step::Asking => "asking",
        Step::Asked => "asked",
        Step::Done => "done",
    }
}

fn state_of(is_allowed: bool) -> &'static str {
    if is_allowed {
        return "Required";
    }
    "Turned off"
}

fn name_class_of(is_allowed: bool) -> &'static str {
    if is_allowed {
        return "min-w-0 flex-1 truncate font-medium";
    }
    "text-muted-foreground min-w-0 flex-1 truncate"
}

fn method_glyph_of(is_allowed: bool) -> AnyView {
    if is_allowed {
        return view! { <ShieldCheckIcon class="text-success-foreground size-4 shrink-0" /> }
            .into_any();
    }
    view! { <LockIcon class="text-muted-foreground size-4 shrink-0" /> }.into_any()
}

#[component]
fn MethodRow(index: usize) -> impl IntoView {
    let method = &METHODS[index];
    view! {
        <li class="flex items-center gap-3 px-3 py-2.5">
            {method_glyph_of(method.is_allowed)}
            <span class=name_class_of(method.is_allowed)>{method.name}</span>
            <span class="text-muted-foreground shrink-0 text-xs">
                {state_of(method.is_allowed)}
            </span>
        </li>
    }
}

#[component]
pub fn AuthKit10() -> impl IntoView {
    let reason_id = StoredValue::new(use_id());
    let step = RwSignal::new(Step::Notice);
    let reason = RwSignal::new(String::new());
    use_after(
        move || step.get() == Step::Redirecting,
        REDIRECT_MS,
        move || step.set(Step::Done),
    );
    let submit = move |event: ev::SubmitEvent| {
        event.prevent_default();
        step.set(Step::Redirecting);
    };
    let go_back = move |_: ()| step.set(Step::Notice);
    let ask = move |_: ()| {
        reason.set(String::new());
        step.set(Step::Asking);
    };
    let send = move |_: ev::MouseEvent| step.set(Step::Asked);

    let is_redirecting = Memo::new(move |_| step.get() == Step::Redirecting);
    let has_no_reason = Memo::new(move |_| reason.with(|reason| reason.trim().is_empty()));
    let notice_step = move || {
        let methods = (0..METHODS.len()).map(|index| view! { <MethodRow index=index /> });
        view! {
            <AuthHead
                mark=|| view! { <CompanyMark seed=ORGANIZATION size=CompanyMarkSize::Lg /> }
                title=format!("{ORGANIZATION} asks for single sign-on")
            >
                "An administrator chose how people sign in. Your password still exists, it no longer opens this workspace."
            </AuthHead>
            <AccountChip name="Joel Banza" email=EMAIL />
            <ul
                aria-label="Ways to sign in"
                class="hairline-ring ring-border divide-border divide-y rounded-lg text-[13px]"
            >
                {methods.collect_view()}
            </ul>
            <form on:submit=submit>
                <SubmitButton
                    label=format!("Continue with {ORGANIZATION}")
                    working_label=format!("Opening {ORGANIZATION}")
                    is_working=is_redirecting
                />
            </form>
            <StepAction is_quiet=true disabled=is_redirecting on_action=ask>
                "Ask for an exception"
            </StepAction>
        }
        .into_any()
    };
    let asking_step = move || {
        view! {
            <AuthHead title="Ask for an exception">
                "Your administrators see this message with your name and email."
            </AuthHead>
            <Field class="gap-0">
                <Label attr:r#for=reason_id.get_value() class="mb-1.5">
                    "Why single sign-on does not work for you"
                </Label>
                <Textarea
                    attr:id=reason_id.get_value()
                    value=reason
                    on_value_change=move |text: String| reason.set(text)
                    attr:placeholder="I am a contractor without a staff account"
                    class="min-h-24"
                />
            </Field>
            <div class="flex flex-col gap-2">
                <Button
                    r#type="button"
                    size=ButtonSize::Lg
                    class="w-full"
                    disabled=has_no_reason
                    on_click=send
                >
                    "Send to administrators"
                </Button>
                <StepAction is_quiet=true on_action=go_back>
                    "Back"
                </StepAction>
            </div>
        }
        .into_any()
    };
    let asked_step = move || {
        view! {
            <DoneStep title="Request sent" action="Back to sign in" on_action=go_back>
                "You get an email at "
                <span class="text-foreground [overflow-wrap:anywhere]">{EMAIL}</span>
                " when an administrator answers."
            </DoneStep>
        }
        .into_any()
    };
    let done_step = move || {
        view! {
            <DoneStep
                title=format!("Welcome to {ORGANIZATION}")
                action="Sign out"
                on_action=go_back
            >
                "Signed in through your staff account."
            </DoneStep>
        }
        .into_any()
    };
    let step_key = Memo::new(move |_| key_of(step.get()));
    let shown_step = move || match step_key.get() {
        "asking" => asking_step(),
        "asked" => asked_step(),
        "done" => done_step(),
        _ => notice_step(),
    };

    view! {
        <AuthCard>
            <StepSwap step_key=step_key>{shown_step}</StepSwap>
        </AuthCard>
    }
}
