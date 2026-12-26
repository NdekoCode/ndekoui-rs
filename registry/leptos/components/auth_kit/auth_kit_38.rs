use leptos::ev;
use leptos::prelude::*;
use ndekoui_leptos::cn;
use ndekoui_leptos::icons::{CircleAlertIcon, CircleCheckIcon, LoaderCircleIcon};
use ndekoui_leptos::toast::{self, ToastOptions};
use ndekoui_leptos::use_id;

use crate::components::auth_kit::parts::account_kit::ENTER;
use crate::components::hooks::use_timeouts::use_timeouts;
use crate::components::ui::auth_card::{ErrorPresence, StepSwap};
use crate::components::ui::button::{Button, ButtonVariant};
use crate::components::ui::copy_button::CopyButton;
use crate::components::ui::field::{Field, FieldLabel};
use crate::components::ui::input::Input;
use crate::components::ui::radio_group::{RadioGroup, RadioGroupItem};
use crate::components::ui::stepper::{
    Stepper, StepperIndicator, StepperItem, StepperSeparator, StepperTitle, StepperTrigger,
};

const TEST_MS: u64 = 1500;

const STEPS: [&str; 4] = ["Protocol", "Your provider", "Connection", "Test"];

const LAST_STEP: usize = STEPS.len();

const PANEL: &str = "bg-card hairline-ring ring-border flex w-full min-w-0 max-w-2xl flex-col gap-6 rounded-xl p-4 text-[13px] shadow-[0_1px_2px_rgb(0_0_0/0.04)] sm:p-6";

const CHOICE: &str = "hairline-ring ring-border has-data-checked:bg-primary/[0.05] has-data-checked:ring-primary/40 flex flex-1 cursor-pointer items-start gap-3 rounded-lg p-3 transition-colors duration-150";

const TESTED: &str =
    "bg-success/10 text-success-foreground flex items-start gap-2 rounded-lg p-3 text-pretty";

const UNTESTED: &str =
    "bg-foreground/[0.03] text-muted-foreground flex items-start gap-2 rounded-lg p-3 text-pretty";

#[derive(Clone, Copy, PartialEq, Eq)]
enum Protocol {
    Saml,
    Oidc,
}

const PROTOCOLS: [Protocol; 2] = [Protocol::Saml, Protocol::Oidc];

#[derive(Clone, Copy, PartialEq, Eq)]
enum Test {
    Untested,
    Running,
    Passed,
    Enabled,
}

type Row = (&'static str, &'static str);

impl Protocol {
    fn value(self) -> &'static str {
        match self {
            Self::Saml => "saml",
            Self::Oidc => "oidc",
        }
    }

    fn label(self) -> &'static str {
        match self {
            Self::Saml => "SAML",
            Self::Oidc => "OpenID Connect",
        }
    }

    fn line(self) -> &'static str {
        match self {
            Self::Saml => "What most company directories offer",
            Self::Oidc => "Shorter to set up when it is available",
        }
    }

    fn given(self) -> [Row; 2] {
        match self {
            Self::Saml => [
                ("Reply address", "https://halden.example/sso/fernhollow/acs"),
                ("Entity ID", "urn:halden:fernhollow"),
            ],
            Self::Oidc => [
                (
                    "Redirect address",
                    "https://halden.example/sso/fernhollow/callback",
                ),
                ("Scopes", "openid email profile"),
            ],
        }
    }

    fn asked(self) -> [Row; 2] {
        match self {
            Self::Saml => [
                (
                    "Metadata address",
                    "https://login.fernhollow.example/metadata",
                ),
                ("Sign in address", "https://login.fernhollow.example/saml"),
            ],
            Self::Oidc => [
                ("Issuer", "https://login.fernhollow.example"),
                ("Client ID", "halden-web"),
            ],
        }
    }
}

fn protocol_of(value: &str) -> Protocol {
    if value == Protocol::Oidc.value() {
        return Protocol::Oidc;
    }
    Protocol::Saml
}

fn needs_address(label: &str) -> bool {
    label != "Client ID"
}

fn problem_of(label: &str, value: &str) -> Option<String> {
    let trimmed = value.trim();
    if trimmed.is_empty() {
        return Some(format!("{label} is missing, copy it from your provider"));
    }
    let is_secure = trimmed.starts_with("https://");
    if needs_address(label) && !is_secure {
        return Some("It has to start with https://".to_string());
    }
    None
}

fn problems_of(protocol: Protocol, values: &[String; 2]) -> [Option<String>; 2] {
    let [first, second] = protocol.asked();
    [
        problem_of(first.0, &values[0]),
        problem_of(second.0, &values[1]),
    ]
}

fn has_none(problems: &[Option<String>; 2]) -> bool {
    problems.iter().all(Option::is_none)
}

fn step_key_of(step: usize) -> &'static str {
    match step {
        1 => "protocol",
        2 => "given",
        3 => "asked",
        _ => "test",
    }
}

fn test_line_of(test: Test) -> &'static str {
    match test {
        Test::Untested => "The test signs you in through your provider. Nobody else is affected.",
        Test::Running => "Signing you in through login.fernhollow.example",
        Test::Passed => "It works. Your provider sent back ines@fernhollow.example.",
        Test::Enabled => "Single sign-on is on. Members use it from their next sign in.",
    }
}

fn progress_line_of(step: usize, is_enabled: bool) -> String {
    if is_enabled {
        return "Members now sign in through your provider.".to_string();
    }
    format!("Step {step} of {LAST_STEP}. Members keep signing in as usual until you turn it on.")
}

fn is_proven(test: Test) -> bool {
    matches!(test, Test::Passed | Test::Enabled)
}

fn test_surface_of(test: Test) -> &'static str {
    if is_proven(test) {
        return TESTED;
    }
    UNTESTED
}

fn empty_values() -> [String; 2] {
    [String::new(), String::new()]
}

fn no_problems() -> [Option<String>; 2] {
    [None, None]
}

#[component]
fn ProtocolStep(
    protocol: RwSignal<Protocol>,
    #[prop(into)] on_pick: Callback<Protocol>,
) -> impl IntoView {
    let group_id = use_id();
    let value = Signal::derive(move || protocol.get().value().to_string());
    let choices = PROTOCOLS.into_iter().map(move |choice| {
        let item_id = format!("{group_id}-{}", choice.value());
        view! {
            <label for=item_id.clone() class=CHOICE>
                <RadioGroupItem id=item_id.clone() value=choice.value() />
                <span class="flex min-w-0 flex-col gap-0.5">
                    <span class="font-medium">{choice.label()}</span>
                    <span class="text-muted-foreground text-xs text-pretty">{choice.line()}</span>
                </span>
            </label>
        }
    });
    view! {
        <RadioGroup
            attr:aria-label="Protocol"
            class="flex flex-col gap-3 sm:flex-row"
            value=value
            on_value_change=move |value: String| on_pick.run(protocol_of(&value))
        >
            {choices.collect_view()}
        </RadioGroup>
    }
}

#[component]
fn GivenStep(protocol: Protocol) -> impl IntoView {
    let rows = protocol.given().into_iter().map(|(label, value)| {
        view! {
            <div class="flex min-h-11 items-center gap-2 ps-3 pe-1.5">
                <div class="flex min-w-0 flex-1 flex-col">
                    <dt class="text-muted-foreground text-xs">{label}</dt>
                    <dd class="truncate font-mono text-xs" title=value>
                        {value}
                    </dd>
                </div>
                <CopyButton text=value label=format!("Copy {label}") />
            </div>
        }
    });
    view! {
        <p class="text-muted-foreground text-pretty">
            "Create an application for Halden at your provider and give it these values."
        </p>
        <dl class="bg-foreground/[0.03] flex flex-col rounded-lg py-1.5">{rows.collect_view()}</dl>
    }
}

#[component]
fn AskedStep(
    protocol: Protocol,
    values: RwSignal<[String; 2]>,
    problems: RwSignal<[Option<String>; 2]>,
) -> impl IntoView {
    let fields = protocol.asked().into_iter().enumerate();
    let fields = fields.map(move |(index, (label, sample))| {
        let value = Signal::derive(move || values.with(|values| values[index].clone()));
        let problem = Signal::derive(move || problems.with(|problems| problems[index].clone()));
        let has_problem = Signal::derive(move || problem.get().is_some());
        let change = move |value: String| {
            values.update(|values| values[index] = value);
            problems.update(|problems| problems[index] = None);
        };
        view! {
            <Field invalid=has_problem class="gap-0">
                <FieldLabel class="mb-1.5">{label}</FieldLabel>
                <Input
                    attr:autocomplete="off"
                    attr:spellcheck="false"
                    attr:placeholder=sample
                    value=value
                    on_value_change=change
                />
                <ErrorPresence error=problem />
            </Field>
        }
    });
    fields.collect_view()
}

fn test_glyph(test: Test) -> AnyView {
    match test {
        Test::Untested => view! { <CircleAlertIcon class="mt-px size-4 shrink-0" /> }.into_any(),
        Test::Running => {
            view! { <LoaderCircleIcon class="mt-px size-4 shrink-0 animate-spin" /> }.into_any()
        }
        _ => view! { <CircleCheckIcon class="mt-px size-4 shrink-0" /> }.into_any(),
    }
}

#[component]
fn TestStep(test: RwSignal<Test>) -> impl IntoView {
    view! {
        <p role="status" class=move || test_surface_of(test.get())>
            {move || test_glyph(test.get())}
            {move || test_line_of(test.get())}
        </p>
    }
}

#[component]
pub fn AuthKit38() -> impl IntoView {
    let step = RwSignal::new(1_usize);
    let protocol = RwSignal::new(Protocol::Saml);
    let values = RwSignal::new(empty_values());
    let problems = RwSignal::new(no_problems());
    let test = RwSignal::new(Test::Untested);
    let timeouts = use_timeouts();
    let is_enabled = Signal::derive(move || test.get() == Test::Enabled);
    let is_running = Signal::derive(move || test.get() == Test::Running);
    let is_first = Signal::derive(move || step.get() == 1);
    let step_key = Signal::derive(move || step_key_of(step.get()));

    let forward = move |event: ev::SubmitEvent| {
        event.prevent_default();
        let position = step.get_untracked();
        if position == 3 {
            let picked = protocol.get_untracked();
            let found = values.with_untracked(|values| problems_of(picked, values));
            let can_go = has_none(&found);
            problems.set(found);
            if !can_go {
                return;
            }
        }
        if position < LAST_STEP {
            step.set(position + 1);
            return;
        }
        if is_proven(test.get_untracked()) {
            test.set(Test::Enabled);
            toast::success("Single sign-on is on", ToastOptions::new());
            return;
        }
        test.set(Test::Running);
        timeouts.schedule(move || test.set(Test::Passed), TEST_MS);
    };
    let back = move |_: ev::MouseEvent| {
        timeouts.clear_all();
        test.set(Test::Untested);
        step.update(|position| *position -= 1);
    };
    let turn_off = move |_: ev::MouseEvent| {
        test.set(Test::Untested);
        step.set(1);
    };
    let pick = move |picked: Protocol| {
        protocol.set(picked);
        values.set(empty_values());
        problems.set(no_problems());
    };
    let content = move || match step.get() {
        1 => view! { <ProtocolStep protocol=protocol on_pick=pick /> }.into_any(),
        2 => view! { <GivenStep protocol=protocol.get_untracked() /> }.into_any(),
        3 => view! {
            <AskedStep protocol=protocol.get_untracked() values=values problems=problems />
        }
        .into_any(),
        _ => view! { <TestStep test=test /> }.into_any(),
    };
    let action = move || match (step.get(), test.get()) {
        (LAST_STEP, Test::Passed) => "Turn on single sign-on",
        (LAST_STEP, _) => "Run the test",
        _ => "Continue",
    };
    let steps = STEPS.into_iter().enumerate().map(move |(index, title)| {
        let number = index + 1;
        let has_next = number < LAST_STEP;
        view! {
            <StepperItem step=number completed=is_enabled disabled=true class="not-last:flex-1">
                <StepperTrigger class="disabled:opacity-100">
                    <StepperIndicator />
                    <StepperTitle class="sr-only sm:not-sr-only">{title}</StepperTitle>
                </StepperTrigger>
                {has_next.then(|| view! { <StepperSeparator /> })}
            </StepperItem>
        }
    });
    let progress = move || {
        let position = step.get();
        progress_line_of(position, is_enabled.get())
    };
    let moves = move || {
        view! {
            <Button
                r#type="button"
                variant=ButtonVariant::Ghost
                disabled=is_first
                on_click=back
            >
                "Back"
            </Button>
            <Button r#type="submit" disabled=is_running>
                {action}
            </Button>
        }
    };

    view! {
        <section aria-label="Single sign-on set-up" class=PANEL>
            <div class="flex flex-col gap-0.5">
                <h2 class="text-sm font-medium">"Set up single sign-on"</h2>
                <p class="text-muted-foreground text-xs text-pretty">{progress}</p>
            </div>
            <Stepper value=step>{steps.collect_view()}</Stepper>
            <form novalidate=true on:submit=forward class="flex flex-col gap-6">
                <StepSwap step_key=step_key>
                    <div class=cn(&["flex flex-col gap-4", ENTER])>{content}</div>
                </StepSwap>
                <div class="flex items-center justify-between gap-2">
                    <Show when=move || is_enabled.get() fallback=moves>
                        <Button
                            r#type="button"
                            variant=ButtonVariant::Outline
                            on_click=turn_off
                        >
                            "Turn off and start over"
                        </Button>
                    </Show>
                </div>
            </form>
        </section>
    }
}
