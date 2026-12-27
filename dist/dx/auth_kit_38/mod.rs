use dioxus::prelude::*;
use ndekoui_dioxus::cn;
use ndekoui_dioxus::icons::{CircleAlertIcon, CircleCheckIcon, LoaderCircleIcon};
use ndekoui_dioxus::toast::{self, ToastOptions};
use ndekoui_dioxus::use_id;

use crate::components::auth_kit_38::parts::account_kit::ENTER;
use crate::components::use_timeouts::use_timeouts;
use crate::components::auth_card::{ErrorPresence, StepSwap};
use crate::components::button::{Button, ButtonVariant};
use crate::components::copy_button::CopyButton;
use crate::components::field::{Field, FieldLabel};
use crate::components::input::Input;
use crate::components::radio_group::{RadioGroup, RadioGroupItem};
use crate::components::stepper::{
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
fn ProtocolStep(protocol: Protocol, on_pick: EventHandler<Protocol>) -> Element {
    let group_id = use_id();
    rsx! {
        RadioGroup {
            aria_label: "Protocol",
            class: "flex flex-col gap-3 sm:flex-row",
            value: protocol.value(),
            on_value_change: move |value: String| on_pick.call(protocol_of(&value)),
            for choice in PROTOCOLS {
                label { key: "{choice.value()}", r#for: "{group_id}-{choice.value()}", class: CHOICE,
                    RadioGroupItem { id: "{group_id}-{choice.value()}", value: choice.value() }
                    span { class: "flex min-w-0 flex-col gap-0.5",
                        span { class: "font-medium", {choice.label()} }
                        span { class: "text-muted-foreground text-xs text-pretty", {choice.line()} }
                    }
                }
            }
        }
    }
}

#[component]
fn GivenStep(protocol: Protocol) -> Element {
    rsx! {
        p { class: "text-muted-foreground text-pretty",
            "Create an application for Halden at your provider and give it these values."
        }
        dl { class: "bg-foreground/[0.03] flex flex-col rounded-lg py-1.5",
            for (label, value) in protocol.given() {
                div { key: "{label}", class: "flex min-h-11 items-center gap-2 ps-3 pe-1.5",
                    div { class: "flex min-w-0 flex-1 flex-col",
                        dt { class: "text-muted-foreground text-xs", "{label}" }
                        dd { class: "truncate font-mono text-xs", title: value, "{value}" }
                    }
                    CopyButton { text: value, label: "Copy {label}" }
                }
            }
        }
    }
}

#[component]
fn AskedStep(
    protocol: Protocol,
    values: [String; 2],
    problems: [Option<String>; 2],
    on_change: EventHandler<(usize, String)>,
) -> Element {
    rsx! {
        for (index, (label, sample)) in protocol.asked().into_iter().enumerate() {
            Field { key: "{label}", invalid: problems[index].is_some(), class: "gap-0",
                FieldLabel { class: "mb-1.5", "{label}" }
                Input {
                    autocomplete: "off",
                    "spellcheck": "false",
                    placeholder: sample,
                    value: values[index].clone(),
                    on_value_change: move |value: String| on_change.call((index, value)),
                }
                ErrorPresence { error: problems[index].clone() }
            }
        }
    }
}

#[component]
fn TestStep(test: Test) -> Element {
    rsx! {
        p { role: "status", class: test_surface_of(test),
            if is_proven(test) {
                CircleCheckIcon { class: "mt-px size-4 shrink-0" }
            } else if test == Test::Running {
                LoaderCircleIcon { class: "mt-px size-4 shrink-0 animate-spin" }
            } else {
                CircleAlertIcon { class: "mt-px size-4 shrink-0" }
            }
            {test_line_of(test)}
        }
    }
}

#[component]
pub fn AuthKit38() -> Element {
    let mut step = use_signal(|| 1_usize);
    let mut protocol = use_signal(|| Protocol::Saml);
    let mut values = use_signal(empty_values);
    let mut problems = use_signal(no_problems);
    let mut test = use_signal(|| Test::Untested);
    let timeouts = use_timeouts();
    let current = step();
    let is_enabled = test() == Test::Enabled;
    let is_running = test() == Test::Running;

    let forward = move |event: FormEvent| {
        event.prevent_default();
        let position = *step.peek();
        if position == 3 {
            let found = problems_of(*protocol.peek(), &values.peek());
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
        if is_proven(*test.peek()) {
            test.set(Test::Enabled);
            toast::success("Single sign-on is on", ToastOptions::new());
            return;
        }
        test.set(Test::Running);
        timeouts.schedule(move || test.set(Test::Passed), TEST_MS);
    };
    let back = move |_: MouseEvent| {
        timeouts.clear_all();
        test.set(Test::Untested);
        let position = *step.peek();
        step.set(position - 1);
    };
    let turn_off = move |_: MouseEvent| {
        test.set(Test::Untested);
        step.set(1);
    };
    let content = match current {
        1 => rsx! {
            ProtocolStep {
                protocol: protocol(),
                on_pick: move |picked: Protocol| {
                    protocol.set(picked);
                    values.set(empty_values());
                    problems.set(no_problems());
                },
            }
        },
        2 => rsx! {
            GivenStep { protocol: protocol() }
        },
        3 => rsx! {
            AskedStep {
                protocol: protocol(),
                values: values(),
                problems: problems(),
                on_change: move |(index, value): (usize, String)| {
                    values.write()[index] = value;
                    problems.write()[index] = None;
                },
            }
        },
        _ => rsx! {
            TestStep { test: test() }
        },
    };
    let action = match (current, test()) {
        (LAST_STEP, Test::Passed) => "Turn on single sign-on",
        (LAST_STEP, _) => "Run the test",
        _ => "Continue",
    };

    rsx! {
        section { "aria-label": "Single sign-on set-up", class: PANEL,
            div { class: "flex flex-col gap-0.5",
                h2 { class: "text-sm font-medium", "Set up single sign-on" }
                p { class: "text-muted-foreground text-xs text-pretty",
                    {progress_line_of(current, is_enabled)}
                }
            }
            Stepper { value: current,
                for (index, title) in STEPS.into_iter().enumerate() {
                    StepperItem {
                        key: "{title}",
                        step: index + 1,
                        completed: is_enabled,
                        disabled: true,
                        class: "not-last:flex-1",
                        StepperTrigger { class: "disabled:opacity-100",
                            StepperIndicator {}
                            StepperTitle { class: "sr-only sm:not-sr-only", "{title}" }
                        }
                        if index + 1 < LAST_STEP {
                            StepperSeparator {}
                        }
                    }
                }
            }
            form { novalidate: true, onsubmit: forward, class: "flex flex-col gap-6",
                StepSwap { step_key: step_key_of(current),
                    div { class: cn(&["flex flex-col gap-4", ENTER]), {content} }
                }
                div { class: "flex items-center justify-between gap-2",
                    if is_enabled {
                        Button { r#type: "button", variant: ButtonVariant::Outline, onclick: turn_off, "Turn off and start over" }
                    } else {
                        Button {
                            r#type: "button",
                            variant: ButtonVariant::Ghost,
                            disabled: current == 1,
                            onclick: back,
                            "Back"
                        }
                        Button { r#type: "submit", disabled: is_running, "{action}" }
                    }
                }
            }
        }
    }
}

/// The parts this component shares with others of its category.
pub mod parts;
