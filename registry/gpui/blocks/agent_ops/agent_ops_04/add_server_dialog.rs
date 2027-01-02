use gpui::{Empty, Role};
use ndekoui_gpui::control;
use ndekoui_gpui::control::prevent_default;
use ndekoui_gpui::icons::{CheckIcon, XIcon};
use ndekoui_gpui::prelude::*;
use ndekoui_gpui::text_field::FormEvent;

use crate::components::lib::demonstration::pressed_solid_of;
use crate::components::ui::animated_size::AnimatedSize;
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::components::ui::chat_motion::Swap;
use crate::components::ui::inline_sheet::{InlineSheet, InlineSheetCloser, InlineSheetSide};
use crate::components::ui::input::Input;
use crate::components::ui::label::Label;
use crate::components::ui::morph_button::{MorphButton, MorphLabels, MorphState};
use crate::components::ui::segments::{Segment, Segments};
use crate::components::ui::spinner::Spinner;

use super::data::{DEMO_NAME, FOUND_TOOLS, Transport, transport_of};
use super::session::{DialogState, McpAction, TestStatus};

fn found_tool_look() -> Look {
    Look::new()
        .bg(theme().card.opacity(0.7))
        .rounded(theme().radius_sm)
        .px_1p5()
        .py_0p5()
        .font_family(MONO)
        .text_size(px(11.0))
        .dark(|look| look.bg(theme().foreground.opacity(0.06)))
}

fn buttons_look() -> Look {
    Look::new()
        .flex()
        .flex_col_reverse()
        .gap_2()
        .at_container(px(384.0), |look| {
            look.flex_row().items_center().justify_end()
        })
}

fn transport_segments() -> Vec<Segment> {
    let remote = Transport::Remote;
    let local = Transport::Local;
    vec![
        Segment::new(remote.value(), remote.word()),
        Segment::new(local.value(), local.word()),
    ]
}

fn address_label_of(transport: Transport) -> &'static str {
    match transport {
        Transport::Remote => "Server URL",
        Transport::Local => "Command",
    }
}

fn address_hint_of(transport: Transport) -> &'static str {
    match transport {
        Transport::Remote => "https://mcp.example.dev/mcp",
        Transport::Local => "node ./mcp/server.js",
    }
}

fn test_state_of(test: TestStatus) -> MorphState {
    match test {
        TestStatus::Idle => MorphState::Idle,
        TestStatus::Testing => MorphState::Busy,
        TestStatus::Connected => MorphState::Done,
        TestStatus::Failed => MorphState::Idle,
    }
}

fn test_labels() -> MorphLabels {
    MorphLabels::new("Test connection", "Testing", "Connected")
}

fn pressed_quiet_of(is_pressed: bool) -> Look {
    if is_pressed {
        return Look::new().scale(0.94).bg(theme().foreground.opacity(0.07));
    }
    Look::new()
}

fn tools_found_of(count: usize) -> String {
    if count == 1 {
        return String::from("1 tool found");
    }
    format!("{count} tools found")
}

fn found_line() -> String {
    let count = FOUND_TOOLS.len();
    let found = tools_found_of(count);
    format!("Connected, {found}")
}

struct TestResult {
    key: Key,
    test: TestStatus,
    failure: Option<&'static str>,
}

component!(TestResult);

impl TestResult {
    #[track_caller]
    pub fn new(test: TestStatus) -> Self {
        Self {
            key: Key::here(),
            test,
            failure: None,
        }
    }

    pub fn failure(mut self, failure: Option<&'static str>) -> Self {
        self.failure = failure;
        self
    }
}

impl RenderOnce for TestResult {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self { test, failure, .. } = self;

        match test {
            TestStatus::Testing => div()
                .look(
                    Look::new()
                        .text_color(theme().muted_foreground)
                        .flex()
                        .items_center()
                        .gap_2()
                        .text_size(px(13.0)),
                )
                .child(Spinner::new().label("Testing the connection"))
                .child("Testing the connection")
                .into_any_element(),
            TestStatus::Failed => {
                let reason = failure.unwrap_or_default();
                div()
                    .look(
                        Look::new()
                            .bg(theme().destructive.opacity(0.1))
                            .flex()
                            .items_start()
                            .gap_2p5()
                            .rounded(theme().radius_lg)
                            .p_3(),
                    )
                    .child(
                        XIcon::new().look(
                            Look::new()
                                .text_color(theme().destructive_ink)
                                .mt_0p5()
                                .size_4()
                                .flex_shrink_0(),
                        ),
                    )
                    .child(
                        div()
                            .look(Look::new().flex().min_w_0().flex_col().gap_0p5())
                            .child(
                                div()
                                    .look(
                                        Look::new()
                                            .text_color(theme().destructive_ink)
                                            .text_size(px(13.0))
                                            .font_weight(FontWeight::MEDIUM),
                                    )
                                    .child("Failed"),
                            )
                            .child(
                                div()
                                    .look(
                                        Look::new()
                                            .text_size(px(13.0))
                                            .line_height(relative(1.625)),
                                    )
                                    .child(reason),
                            ),
                    )
                    .into_any_element()
            }
            TestStatus::Connected => {
                let line = found_line();
                div()
                    .look(
                        Look::new()
                            .bg(theme().success.opacity(0.1))
                            .flex()
                            .items_start()
                            .gap_2p5()
                            .rounded(theme().radius_lg)
                            .p_3(),
                    )
                    .child(
                        CheckIcon::new().look(
                            Look::new()
                                .text_color(theme().success_foreground)
                                .mt_0p5()
                                .size_4()
                                .flex_shrink_0(),
                        ),
                    )
                    .child(
                        div()
                            .look(Look::new().flex().min_w_0().flex_col().gap_2())
                            .child(
                                div()
                                    .look(
                                        Look::new()
                                            .text_color(theme().success_foreground)
                                            .text_size(px(13.0))
                                            .font_weight(FontWeight::MEDIUM),
                                    )
                                    .child(line),
                            )
                            .child(
                                div()
                                    .look(Look::new().flex().flex_wrap().gap_1())
                                    .role(Role::List)
                                    .children(FOUND_TOOLS.iter().map(|tool| {
                                        div().id(tool.name).look(found_tool_look()).child(tool.name)
                                    })),
                            ),
                    )
                    .into_any_element()
            }
            TestStatus::Idle => Empty.into_any_element(),
        }
    }
}

pub struct AddServerDialog {
    key: Key,
    dialog: DialogState,
    pressed: Option<&'static str>,
    on_action: EventHandler<McpAction>,
    on_test: EventHandler<()>,
    on_add: EventHandler<()>,
    on_close: EventHandler<()>,
}

component!(AddServerDialog);

#[allow(dead_code)]
impl AddServerDialog {
    #[track_caller]
    pub fn new(dialog: DialogState) -> Self {
        Self {
            key: Key::here(),
            dialog,
            pressed: None,
            on_action: Callback::new(|_| {}),
            on_test: Callback::new(|_| {}),
            on_add: Callback::new(|_| {}),
            on_close: Callback::new(|_| {}),
        }
    }

    pub fn pressed(mut self, pressed: Option<&'static str>) -> Self {
        self.pressed = pressed;
        self
    }

    pub fn on_action(mut self, on_action: impl Fn(McpAction) + 'static) -> Self {
        self.on_action = Callback::new(on_action);
        self
    }

    pub fn on_test(mut self, on_test: impl Fn(()) + 'static) -> Self {
        self.on_test = Callback::new(on_test);
        self
    }

    pub fn on_add(mut self, on_add: impl Fn(()) + 'static) -> Self {
        self.on_add = Callback::new(on_add);
        self
    }

    pub fn on_close(mut self, on_close: impl Fn(()) + 'static) -> Self {
        self.on_close = Callback::new(on_close);
        self
    }
}

impl RenderOnce for AddServerDialog {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            dialog,
            pressed,
            on_action,
            on_test,
            on_add,
            on_close,
            ..
        } = self;

        let title_id = use_id(window, cx);
        let labelled_by = title_id.clone();
        let name_id = use_id(window, cx);
        let name_for = name_id.clone();
        let address_id = use_id(window, cx);
        let address_for = address_id.clone();
        let is_testing = dialog.test == TestStatus::Testing;
        let can_add = dialog.test == TestStatus::Connected;
        let is_invalid = dialog.test == TestStatus::Failed;
        let address_label = address_label_of(dialog.transport);
        let address_hint = address_hint_of(dialog.transport);
        let transport_value = dialog.transport.value();
        let is_test_pressed = pressed == Some("test");
        let test_look = cn([
            Look::new().at_container(px(384.0), |look| look.mr_auto()),
            pressed_quiet_of(is_test_pressed),
        ]);
        let is_confirm_pressed = pressed == Some("confirm");
        let add_look = pressed_solid_of(is_confirm_pressed);
        let pick_transport = {
            let on_action = on_action.clone();
            move |value: String| {
                let picked = transport_of(&value);
                on_action.call(McpAction::Transport(picked));
            }
        };
        let submit = {
            let can_add = can_add.clone();
            move |_: FormEvent| {
                prevent_default();
                if can_add {
                    on_add.call(());
                }
            }
        };

        InlineSheet::new()
            .labelled_by(labelled_by)
            .close_label("Close the dialog")
            .side(InlineSheetSide::Center)
            .closer(InlineSheetCloser::None)
            .is_open(dialog.is_open)
            .panel_look(Look::new().text_color(theme().card_foreground).p_6())
            .on_close({
                let on_close = on_close.clone();
                move |event| on_close.call(event)
            })
            .child(
                control::form(
                    submit,
                    div()
                        .child(
                            AnimatedSize::new()
                                .content_look(Look::new().flex().flex_col().gap_4())
                                .child(
                                    div()
                                        .look(Look::new().flex().flex_col().gap_1p5().pr_8())
                                        .child(
                                            div()
                                                .look(
                                                    Look::new()
                                                        .text_lg()
                                                        .line_height(relative(1.25))
                                                        .font_weight(FontWeight::SEMIBOLD),
                                                )
                                                .child("Add a server"),
                                        )
                                        .child(
                                            div()
                                                .look(
                                                    Look::new()
                                                        .text_color(theme().muted_foreground)
                                                        .text_size(px(13.0)),
                                                )
                                                .child(
                                                    "Test the connection first. The agent only gets the tools the server lists.",
                                                ),
                                        ),
                                )
                                .child(
                                    div()
                                        .look(Look::new().flex().flex_col().gap_1p5())
                                        .child(Label::new().r#for(name_for).child("Name"))
                                        .child(
                                            Input::new()
                                                .id(name_id)
                                                .data("dialog-first", true)
                                                .placeholder(DEMO_NAME)
                                                .value(dialog.name.clone())
                                                .disabled(is_testing)
                                                .on_value_change({
                                                    let on_action = on_action.clone();
                                                    move |text: String| on_action.call(McpAction::Named(text))
                                                }),
                                        ),
                                )
                                .child(
                                    div()
                                        .look(Look::new().flex().flex_col().gap_1p5())
                                        .child(
                                            div()
                                                .look(
                                                    Look::new()
                                                        .text_size(px(13.0))
                                                        .line_height(relative(1.0))
                                                        .font_weight(FontWeight::MEDIUM),
                                                )
                                                .child("Transport"),
                                        )
                                        .child(
                                            Segments::new()
                                                .look(Look::new().w(rems(11.0)))
                                                .value(transport_value)
                                                .segments(transport_segments())
                                                .on_value_change(pick_transport)
                                                .label("Transport"),
                                        ),
                                )
                                .child(
                                    div()
                                        .look(Look::new().flex().flex_col().gap_1p5())
                                        .child(
                                            Label::new()
                                                .r#for(address_for)
                                                .child(
                                                    Swap::new()
                                                        .swap_key(address_label)
                                                        .content(move || address_label),
                                                ),
                                        )
                                        .child(
                                            Input::new()
                                                .look(Look::new().font_family(MONO))
                                                .id(address_id)
                                                .placeholder(address_hint)
                                                .aria_invalid(is_invalid)
                                                .value(dialog.address.clone())
                                                .disabled(is_testing)
                                                .on_value_change(move |text: String| {
                                                    on_action.call(McpAction::Addressed(text))
                                                }),
                                        ),
                                )
                                .child(
                                    div()
                                        .look(Look::new().empty(|look| look.hidden()))
                                        .child(TestResult::new(dialog.test).failure(dialog.failure)),
                                )
                                .child(
                                    div()
                                        .look(buttons_look())
                                        .child(
                                            MorphButton::new()
                                                .look(test_look)
                                                .r#type("button")
                                                .variant(ButtonVariant::Outline)
                                                .state(test_state_of(dialog.test))
                                                .labels(test_labels())
                                                .on_click(move |_| on_test.call(())),
                                        )
                                        .child(
                                            Button::new()
                                                .r#type("button")
                                                .variant(ButtonVariant::Ghost)
                                                .on_click({
                                                    let on_close = on_close.clone();
                                                    move |_| on_close.call(())
                                                })
                                                .child("Cancel"),
                                        )
                                        .child(
                                            Button::new()
                                                .look(add_look)
                                                .r#type("submit")
                                                .disabled(!can_add)
                                                .child("Add server"),
                                        ),
                                ),
                        ),
                ),
            )
            .child(
                Button::new()
                    .look(
                        Look::new()
                            .text_color(theme().muted_foreground)
                            .absolute()
                            .top_3()
                            .right_3(),
                    )
                    .r#type("button")
                    .variant(ButtonVariant::Ghost)
                    .size(ButtonSize::IconSm)
                    .aria_label("Close")
                    .on_click(move |_| on_close.call(()))
                    .child(XIcon::new()),
            )
    }
}
