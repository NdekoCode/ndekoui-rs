pub mod data;
pub mod parts;
pub mod television;

use leptos::ev;
use leptos::prelude::*;
use ndekoui_leptos::icons::{MonitorIcon, SmartphoneIcon};

use crate::components::ui::auth_card::{AuthCard, StepSwap, SubmitButton, use_countdown};
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::components::ui::live_region::LiveRegion;

use self::data::{
    APPROVE_MS, CODE_SECONDS, LINK_PAGE, PERSON, PRODUCT_NAME, Screen, code_at, code_problem_of,
};
use self::parts::{BrandLine, StepTitle, TextField, focus_problem, use_delay};
use self::television::Television;

const TYPE_CODE: &str = "type";

const CONFIRM: &str = "confirm";

const FINISHED: &str = "finished";

fn announcement_of(screen: Screen) -> &'static str {
    match screen {
        Screen::Waiting => "",
        Screen::Expired => "The code on the television has expired",
        Screen::Denied => "The television was refused",
        Screen::SignedIn => "The television is signed in",
    }
}

fn finished_title_of(screen: Screen) -> &'static str {
    if screen == Screen::SignedIn {
        return "Look at your television";
    }
    "Television refused"
}

fn finished_line_of(screen: Screen) -> &'static str {
    if screen == Screen::SignedIn {
        return "It is signed in as you. You can put this phone down.";
    }
    "It stays signed out. If you did not ask for this, nothing else is needed."
}

#[component]
pub fn Auth16() -> impl IntoView {
    let screen = RwSignal::new(Screen::Waiting);
    let turn = RwSignal::new(0_usize);
    let seconds = use_countdown();
    let step = RwSignal::new(TYPE_CODE);
    let has_moved = RwSignal::new(false);
    let code = RwSignal::new(String::new());
    let code_error = RwSignal::new(None::<String>);
    let is_approving = RwSignal::new(false);

    seconds.set(CODE_SECONDS);

    Effect::new(move |_| {
        let is_over = seconds.get() == 0;
        let was_waiting = screen.get_untracked() == Screen::Waiting;
        if is_over && was_waiting {
            screen.set(Screen::Expired);
        }
    });

    use_delay(is_approving, APPROVE_MS, move || {
        is_approving.set(false);
        screen.set(Screen::SignedIn);
        step.set(FINISHED);
    });

    let new_code = move || {
        turn.update(|turn| *turn += 1);
        seconds.set(CODE_SECONDS);
        code.set(String::new());
        code_error.set(None);
        is_approving.set(false);
        screen.set(Screen::Waiting);
        step.set(TYPE_CODE);
    };

    let check = move |event: ev::SubmitEvent| {
        event.prevent_default();
        let problem = code.with_untracked(|code| {
            code_problem_of(code, turn.get_untracked(), screen.get_untracked())
        });
        let has_problem = problem.is_some();
        code_error.set(problem);
        if has_problem {
            focus_problem();
            return;
        }
        has_moved.set(true);
        step.set(CONFIRM);
    };

    let approve = move |event: ev::SubmitEvent| {
        event.prevent_default();
        is_approving.set(true);
    };

    let refuse = move |_: ev::MouseEvent| {
        screen.set(Screen::Denied);
        step.set(FINISHED);
    };

    let type_step = move || {
        let takes_focus = has_moved.get_untracked();
        view! {
            <StepTitle title="Link a television" takes_focus=takes_focus>
                "Type the code you see on the big screen."
            </StepTitle>
            <form novalidate=true on:submit=check class="flex flex-col gap-4">
                <TextField
                    label="Code"
                    placeholder="FERN-0000"
                    hint="Four letters and four digits. The hyphen is optional."
                    value=code
                    error=code_error
                />
                <SubmitButton label="Continue" working_label="Checking" is_working=false />
            </form>
        }
    };

    let answer_view = move || {
        let is_live = screen.get() == Screen::Waiting;
        if is_live {
            return view! {
                <form on:submit=approve class="flex flex-col gap-2">
                    <SubmitButton
                        label="Approve"
                        working_label="Signing the television in"
                        is_working=is_approving
                    />
                    <Button
                        r#type="button"
                        variant=ButtonVariant::Outline
                        size=ButtonSize::Lg
                        class="w-full"
                        disabled=is_approving
                        on_click=refuse
                    >
                        "Refuse"
                    </Button>
                </form>
            }
            .into_any();
        }
        view! {
            <p class="text-muted-foreground text-[13px] text-pretty">
                "The code expired while you were here. Ask the television for a new one."
            </p>
            <Button
                variant=ButtonVariant::Outline
                size=ButtonSize::Lg
                class="w-full"
                on_click=move |_: ev::MouseEvent| new_code()
            >
                "Get a new code"
            </Button>
        }
        .into_any()
    };

    let confirm_step = move || {
        view! {
            <StepTitle title="Is this your television?" takes_focus=true>
                "Approve only if you can see it right now."
            </StepTitle>
            <dl class="bg-foreground/[0.035] grid grid-cols-[auto_minmax(0,1fr)] gap-x-6 gap-y-2 rounded-lg p-4 text-[13px]">
                <dt class="text-muted-foreground">"Device"</dt>
                <dd class="truncate text-right font-medium">"Living room television"</dd>
                <dt class="text-muted-foreground">"Code"</dt>
                <dd class="text-right font-medium tabular-nums">
                    {move || code_at(turn.get())}
                </dd>
                <dt class="text-muted-foreground">"Signs in as"</dt>
                <dd class="truncate text-right font-medium">{PERSON}</dd>
            </dl>
            {answer_view}
        }
    };

    let finished_step = move || {
        let title = Signal::derive(move || finished_title_of(screen.get()).to_string());
        view! {
            <StepTitle title=title takes_focus=true>
                {move || finished_line_of(screen.get())}
            </StepTitle>
            <Button
                variant=ButtonVariant::Outline
                size=ButtonSize::Lg
                class="w-full"
                on_click=move |_: ev::MouseEvent| new_code()
            >
                "Link again"
            </Button>
        }
    };

    let shown_step = move || match step.get() {
        TYPE_CODE => type_step().into_any(),
        CONFIRM => confirm_step().into_any(),
        _ => finished_step().into_any(),
    };
    let announcement = Signal::derive(move || announcement_of(screen.get()).to_string());

    view! {
        <div
            data-auth-page="true"
            class="bg-sidebar text-foreground flex min-h-dvh w-full flex-col gap-8 px-4 py-6 sm:px-8"
        >
            <LiveRegion message=announcement />
            <header class="mx-auto w-full max-w-6xl">
                <BrandLine name=PRODUCT_NAME>
                    <MonitorIcon class="size-4" />
                </BrandLine>
            </header>
            <main class="mx-auto grid w-full max-w-6xl flex-1 items-center gap-10 lg:grid-cols-[minmax(0,1fr)_25rem]">
                <Television
                    screen=screen
                    turn=turn
                    seconds=seconds
                    on_new_code=move |_: ()| new_code()
                />
                <div class="flex flex-col items-center gap-3">
                    <p class="text-muted-foreground flex items-center gap-1.5 text-xs">
                        <SmartphoneIcon class="size-3.5" />
                        {format!("On your phone, {LINK_PAGE}")}
                    </p>
                    <AuthCard>
                        <StepSwap step_key=step>{shown_step}</StepSwap>
                    </AuthCard>
                </div>
            </main>
        </div>
    }
}
