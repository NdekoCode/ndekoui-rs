use gpui::{ClickEvent, Role};
use ndekoui_gpui::control::prevent_default;
use ndekoui_gpui::drawing::{Drawing, RenderRoots, Roots, roots};
use ndekoui_gpui::icons::{CircleAlertIcon, CircleCheckIcon, LoaderCircleIcon};
use ndekoui_gpui::prelude::*;
use ndekoui_gpui::text_field::FormEvent;
use ndekoui_gpui::toast::ToastOptions;
use ndekoui_gpui::{control, html, toast};

use crate::components::auth_kit::parts::account_kit::enter_look;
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

fn panel_look() -> Look {
    Look::new()
        .bg(theme().card)
        .ring(theme().hairline, theme().border)
        .flex()
        .w_full()
        .min_w_0()
        .max_w(rems(42.0))
        .flex_col()
        .gap_6()
        .rounded(theme().radius_xl)
        .p_4()
        .text_size(px(13.0))
        .shadow_css(&[BoxShadow::new(px(0.0), px(1.0), black().opacity(0.04)).blur_radius(px(2.0))])
        .sm(|look| look.p_6())
}

fn choice_look() -> Look {
    Look::new()
        .ring(theme().hairline, theme().border)
        .flex()
        .flex_1()
        .cursor_pointer()
        .items_start()
        .gap_3()
        .rounded(theme().radius_lg)
        .p_3()
        .transition(Moves::COLORS, 150, Curve::Default)
        .has_data("checked", |look| {
            look.bg(theme().primary.opacity(0.05))
                .ring_color(theme().primary.opacity(0.4))
        })
}

fn tested_look() -> Look {
    Look::new()
        .bg(theme().success.opacity(0.1))
        .text_color(theme().success_foreground)
        .flex()
        .items_start()
        .gap_2()
        .rounded(theme().radius_lg)
        .p_3()
}

fn untested_look() -> Look {
    Look::new()
        .bg(theme().foreground.opacity(0.03))
        .text_color(theme().muted_foreground)
        .flex()
        .items_start()
        .gap_2()
        .rounded(theme().radius_lg)
        .p_3()
}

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

fn test_surface_of(test: Test) -> Look {
    if is_proven(test) {
        return tested_look();
    }
    untested_look()
}

fn empty_values() -> [String; 2] {
    [String::new(), String::new()]
}

fn no_problems() -> [Option<String>; 2] {
    [None, None]
}

struct ProtocolStep {
    key: Key,
    protocol: Protocol,
    on_pick: EventHandler<Protocol>,
}

component!(ProtocolStep);

impl ProtocolStep {
    #[track_caller]
    pub fn new(protocol: Protocol) -> Self {
        Self {
            key: Key::here(),
            protocol,
            on_pick: Callback::new(|_| {}),
        }
    }

    pub fn on_pick(mut self, on_pick: impl Fn(Protocol) + 'static) -> Self {
        self.on_pick = Callback::new(on_pick);
        self
    }
}

impl RenderOnce for ProtocolStep {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            protocol, on_pick, ..
        } = self;

        let group_id = use_id(window, cx);
        RadioGroup::new()
            .look(
                Look::new()
                    .flex()
                    .flex_col()
                    .gap_3()
                    .sm(|look| look.flex_row()),
            )
            .aria_label("Protocol")
            .value(protocol.value())
            .on_value_change(move |value: String| on_pick.call(protocol_of(&value)))
            .children(PROTOCOLS.into_iter().map(|choice| {
                html::label()
                    .key(choice.value())
                    .look(choice_look())
                    .r#for(format!("{group_id}-{}", choice.value()))
                    .child(
                        RadioGroupItem::new()
                            .id(format!("{group_id}-{}", choice.value()))
                            .value(choice.value()),
                    )
                    .child(
                        div()
                            .look(Look::new().flex().min_w_0().flex_col().gap_0p5())
                            .child(
                                div()
                                    .look(Look::new().font_weight(FontWeight::MEDIUM))
                                    .child(choice.label()),
                            )
                            .child(
                                div()
                                    .look(
                                        Look::new()
                                            .text_color(theme().muted_foreground)
                                            .text_xs()
                                            .line_height(rems(1.0)),
                                    )
                                    .child(choice.line()),
                            ),
                    )
            }))
    }
}

struct GivenStep {
    key: Key,
    protocol: Protocol,
}

roots!(GivenStep);

impl GivenStep {
    #[track_caller]
    pub fn new(protocol: Protocol) -> Self {
        Self {
            key: Key::here(),
            protocol,
        }
    }
}

impl RenderRoots for GivenStep {
    fn render_roots(self, _: &mut Window, _: &mut App) -> Roots {
        let Self { protocol, .. } = self;

        Roots::new()
            .child(
                div()
                    .look(Look::new().text_color(theme().muted_foreground))
                    .child(
                        "Create an application for Halden at your provider and give it these values.",
                    ),
            )
            .child(
                div()
                    .look(
                        Look::new()
                            .bg(theme().foreground.opacity(0.03))
                            .flex()
                            .flex_col()
                            .rounded(theme().radius_lg)
                            .py_1p5(),
                    )
                    .children(
                        protocol
                            .given()
                            .into_iter()
                            .map(|(label, value)| {
                                div()
                                    .id(label)
                                    .look(
                                        Look::new()
                                            .flex()
                                            .min_h_11()
                                            .items_center()
                                            .gap_2()
                                            .pl_3()
                                            .pr_1p5(),
                                    )
                                    .child(
                                        div()
                                            .look(Look::new().flex().min_w_0().flex_1().flex_col())
                                            .child(
                                                div()
                                                    .look(
                                                        Look::new()
                                                            .text_color(theme().muted_foreground)
                                                            .text_xs()
                                                            .line_height(rems(1.0)),
                                                    )
                                                    .child(label),
                                            )
                                            .child(
                                                html::tag()
                                                    .look(
                                                        Look::new()
                                                            .truncate()
                                                            .font_family(MONO)
                                                            .text_xs()
                                                            .line_height(rems(1.0)),
                                                    )
                                                    .title(value)
                                                    .child(value),
                                            ),
                                    )
                                    .child(
                                        CopyButton::new().text(value).label(format!("Copy {label}")),
                                    )
                            }),
                    ),
            )
    }
}

struct AskedStep {
    key: Key,
    protocol: Protocol,
    values: [String; 2],
    problems: [Option<String>; 2],
    on_change: EventHandler<(usize, String)>,
}

roots!(AskedStep);

impl AskedStep {
    #[track_caller]
    pub fn new(protocol: Protocol, values: [String; 2], problems: [Option<String>; 2]) -> Self {
        Self {
            key: Key::here(),
            protocol,
            values,
            problems,
            on_change: Callback::new(|_| {}),
        }
    }

    pub fn on_change(mut self, on_change: impl Fn((usize, String)) + 'static) -> Self {
        self.on_change = Callback::new(on_change);
        self
    }
}

impl RenderRoots for AskedStep {
    fn render_roots(self, _: &mut Window, _: &mut App) -> Roots {
        let Self {
            protocol,
            values,
            problems,
            on_change,
            ..
        } = self;

        Roots::new().children(protocol.asked().into_iter().enumerate().map(
            |(index, (label, sample))| {
                Field::new()
                    .key(label)
                    .look(Look::new().gap_0())
                    .invalid(problems[index].is_some())
                    .child(FieldLabel::new().look(Look::new().mb_1p5()).child(label))
                    .child(
                        Input::new()
                            .placeholder(sample)
                            .value(values[index].clone())
                            .on_value_change({
                                let index = index.clone();
                                let on_change = on_change.clone();
                                move |value: String| on_change.call((index, value))
                            }),
                    )
                    .child(ErrorPresence::new().error(problems[index].clone()))
            },
        ))
    }
}

struct TestStep {
    key: Key,
    test: Test,
}

component!(TestStep);

impl TestStep {
    #[track_caller]
    pub fn new(test: Test) -> Self {
        Self {
            key: Key::here(),
            test,
        }
    }
}

impl RenderOnce for TestStep {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self { test, .. } = self;

        div()
            .look(test_surface_of(test))
            .role(Role::Status)
            .map(|parent| {
                if is_proven(test) {
                    return parent.child(
                        CircleCheckIcon::new().look(Look::new().mt_px().size_4().flex_shrink_0()),
                    );
                }
                if test == Test::Running {
                    return parent.child(
                        LoaderCircleIcon::new().look(
                            Look::new()
                                .mt_px()
                                .size_4()
                                .flex_shrink_0()
                                .animate(Animation::Spin),
                        ),
                    );
                }
                parent.child(
                    CircleAlertIcon::new().look(Look::new().mt_px().size_4().flex_shrink_0()),
                )
            })
            .child(test_line_of(test))
    }
}

pub struct AuthKit38 {
    key: Key,
}

component!(AuthKit38);
ndekoui_gpui::default_new!(AuthKit38);

#[allow(dead_code)]
impl AuthKit38 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for AuthKit38 {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let step = use_signal(window, cx, || 1_usize);
        let protocol = use_signal(window, cx, || Protocol::Saml);
        let values = use_signal(window, cx, empty_values);
        let problems = use_signal(window, cx, no_problems);
        let test = use_signal(window, cx, || Test::Untested);
        let timeouts = use_timeouts(window, cx);
        let current = step();
        let is_enabled = test() == Test::Enabled;
        let is_running = test() == Test::Running;

        let forward = {
            let problems = problems.clone();
            let protocol = protocol.clone();
            let step = step.clone();
            let test = test.clone();
            let timeouts = timeouts.clone();
            let values = values.clone();
            move |_: FormEvent| {
                prevent_default();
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
                timeouts.schedule(
                    {
                        let test = test.clone();
                        move || test.set(Test::Passed)
                    },
                    TEST_MS,
                );
            }
        };
        let back = {
            let step = step.clone();
            let test = test.clone();
            move |_: ClickEvent| {
                timeouts.clear_all();
                test.set(Test::Untested);
                let position = *step.peek();
                step.set(position - 1);
            }
        };
        let turn_off = {
            let test = test.clone();
            move |_: ClickEvent| {
                test.set(Test::Untested);
                step.set(1);
            }
        };
        let content = Drawing::new({
            let current = current.clone();
            let test = test.clone();
            move || match current {
                1 => ProtocolStep::new(protocol())
                    .on_pick({
                        let problems = problems.clone();
                        let protocol = protocol.clone();
                        let values = values.clone();
                        move |picked: Protocol| {
                            protocol.set(picked);
                            values.set(empty_values());
                            problems.set(no_problems());
                        }
                    })
                    .into_any_element(),
                2 => GivenStep::new(protocol()).into_any_element(),
                3 => AskedStep::new(protocol(), values(), problems())
                    .on_change({
                        let problems = problems.clone();
                        let values = values.clone();
                        move |(index, value): (usize, String)| {
                            values.write()[index] = value;
                            problems.write()[index] = None;
                        }
                    })
                    .into_any_element(),
                _ => TestStep::new(test()).into_any_element(),
            }
        });
        let action = match (current, test()) {
            (LAST_STEP, Test::Passed) => "Turn on single sign-on",
            (LAST_STEP, _) => "Run the test",
            _ => "Continue",
        };

        div()
            .look(panel_look())
            .role(Role::Region)
            .aria_label("Single sign-on set-up")
            .child(
                div()
                    .look(Look::new().flex().flex_col().gap_0p5())
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .text_sm()
                                    .line_height(rems(1.25))
                                    .font_weight(FontWeight::MEDIUM),
                            )
                            .child("Set up single sign-on"),
                    )
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .text_color(theme().muted_foreground)
                                    .text_xs()
                                    .line_height(rems(1.0)),
                            )
                            .child(progress_line_of(current, is_enabled)),
                    ),
            )
            .child(
                Stepper::new()
                    .value(current)
                    .children(STEPS.into_iter().enumerate().map(|(index, title)| {
                        StepperItem::new()
                            .key(title)
                            .look(Look::new().not_last(|look| look.flex_1()))
                            .step(index + 1)
                            .completed(is_enabled)
                            .disabled(true)
                            .child(
                                StepperTrigger::new()
                                    .look(Look::new().disabled(|look| look.opacity(1.0)))
                                    .child(StepperIndicator::new())
                                    .child(
                                        StepperTitle::new()
                                            .look(Look::new().sr_only().sm(|look| {
                                                look.relative()
                                                    .w_auto()
                                                    .h_auto()
                                                    .overflow_visible()
                                                    .visible()
                                            }))
                                            .child(title),
                                    ),
                            )
                            .when(index + 1 < LAST_STEP, |parent| {
                                parent.child(StepperSeparator::new())
                            })
                    })),
            )
            .child(control::form(
                forward,
                div()
                    .look(Look::new().flex().flex_col().gap_6())
                    .child(
                        StepSwap::new()
                            .step_key(step_key_of(current))
                            .content(move || {
                                div()
                                    .look(cn([Look::new().flex().flex_col().gap_4(), enter_look()]))
                                    .child(content.clone())
                            }),
                    )
                    .child(
                        div()
                            .look(Look::new().flex().items_center().justify_between().gap_2())
                            .map(|parent| {
                                if is_enabled {
                                    return parent.child(
                                        Button::new()
                                            .r#type("button")
                                            .variant(ButtonVariant::Outline)
                                            .on_click(turn_off)
                                            .child("Turn off and start over"),
                                    );
                                }
                                parent
                                    .child(
                                        Button::new()
                                            .r#type("button")
                                            .variant(ButtonVariant::Ghost)
                                            .disabled(current == 1)
                                            .on_click(back)
                                            .child("Back"),
                                    )
                                    .child(
                                        Button::new()
                                            .r#type("submit")
                                            .disabled(is_running)
                                            .child(action),
                                    )
                            }),
                    ),
            ))
    }
}
