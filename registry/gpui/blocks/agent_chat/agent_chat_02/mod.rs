pub mod artifact_panel;
pub mod data;
pub mod session;
pub mod split;

use gpui::{FocusHandle, KeyDownEvent, Role};
use ndekoui_gpui::control::prevent_default;
use ndekoui_gpui::html;
use ndekoui_gpui::html::WebKey;
use ndekoui_gpui::icons::{ArrowUpIcon, CodeIcon, FeatherIcon};
use ndekoui_gpui::prelude::*;

use crate::components::hooks::use_session::use_session;
use crate::components::hooks::use_timeouts::use_timeouts;
use crate::components::lib::demonstration::{pressed_solid_of, spoken_unless};
use crate::components::ui::button::{Button, ButtonSize};
use crate::components::ui::inline_sheet::{InlineSheet, InlineSheetCloser, InlineSheetSide};
use crate::components::ui::live_duration::ClockGate;
use crate::components::ui::live_region::LiveRegion;
use crate::components::ui::replay_button::ReplayButton;

use self::artifact_panel::ArtifactPanel;
use self::data::{FILE_NAME, FIRST_REPLY, SECOND_REPLY};
use self::session::{APPLY_MS, ArtifactAction, Stage, can_send_at, session};
use self::split::{DEFAULT_SPLIT, ResizeHandle, split_value_of};

fn assistant_tile_look() -> Look {
    Look::new()
        .gem_plate(theme().primary)
        .flex()
        .size_7()
        .flex_shrink_0()
        .items_center()
        .justify_center()
        .rounded(theme().radius_lg)
}

fn version_card_look() -> Look {
    Look::new()
        .bg(theme().card)
        .ring_width(theme().hairline)
        .flex()
        .h_11()
        .w_fit()
        .max_w_full()
        .cursor_pointer()
        .items_center()
        .gap_2p5()
        .rounded(theme().radius_xl)
        .pl_2()
        .pr_3()
        .text_left()
        .shadow_css(&[BoxShadow::new(px(0.0), px(1.0), black().opacity(0.04)).blur_radius(px(2.0))])
        .transition(Moves::COLORS | Moves::SHADOW, 150, Curve::Default)
        .hover(|look| look.bg(theme().foreground.opacity(0.03)))
        .focus_visible(|look| look.ring(px(2.0), theme().ring))
        .active(|look| look.scale(0.97))
        .dark(|look| look.bg(theme().foreground.opacity(0.04)))
}

fn composer_look() -> Look {
    Look::new()
        .bg(theme().card)
        .ring(theme().hairline, theme().foreground.opacity(0.12))
        .flex()
        .items_end()
        .gap_2()
        .rounded(theme().radius_2xl)
        .p_2()
        .shadow_css(&[BoxShadow::new(px(0.0), px(1.0), black().opacity(0.05)).blur_radius(px(2.0))])
        .transition(Moves::SHADOW, 150, Curve::Default)
        .has_focus_visible(|look| look.ring(px(3.0), theme().ring.opacity(0.25)))
        .dark(|look| {
            look.bg(theme().foreground.opacity(0.04))
                .ring_color(theme().foreground.opacity(0.15))
        })
}

fn textarea_look() -> Look {
    Look::new()
        .min_h_12()
        .flex_1()
        .bg(transparent_black())
        .px_1p5()
        .py_1()
        .text_base()
        .line_height(relative(1.5))
        .placeholder(|look| look.text_color(theme().muted_foreground.opacity(0.75)))
        .md(|look| look.text_size(px(13.0)))
}

fn artifact_aside_look() -> Look {
    Look::new()
        .bg(theme().card)
        .ring(theme().hairline, theme().border)
        .hidden()
        .min_w_0()
        .flex_1()
        .rounded(theme().radius_xl)
        .p_4()
        .shadow_css(&[BoxShadow::new(px(0.0), px(1.0), black().opacity(0.04)).blur_radius(px(2.0))])
        .at_container(px(768.0), |look| look.flex())
}

fn placeholder_of(stage: Stage) -> &'static str {
    match stage {
        Stage::Idle => "Ask for a section of your page",
        Stage::Written => "Ask for a change",
        Stage::Revised => "Replay to run the demonstration again",
        _ => "The assistant is writing",
    }
}

fn announcement_of(stage: Stage) -> &'static str {
    match stage {
        Stage::Written => "The first version is ready in the artifact.",
        Stage::Revised => "The second version is ready. Changes shows what moved.",
        _ => "",
    }
}

fn is_send_key(event: &KeyDownEvent) -> bool {
    let is_enter = html::key_of(&event) == WebKey::Enter;
    let is_new_line = event.keystroke.modifiers.shift;
    let is_composing = html::is_composing(&event);
    let is_plain_enter = is_enter && !is_new_line;
    is_plain_enter && !is_composing
}

fn current_card_of(is_current: bool) -> Look {
    if is_current {
        return Look::new().ring_color(theme().primary.opacity(0.5));
    }
    Look::new().ring_color(theme().foreground.opacity(0.12))
}

fn assistant_tile() -> AnyElement {
    div()
        .look(assistant_tile_look())
        .data("aria-hidden", true)
        .child(FeatherIcon::new().look(Look::new().size_4()))
        .into_any_element()
}

struct PersonMessage {
    key: Key,
    text: String,
}

component!(PersonMessage);

impl PersonMessage {
    #[track_caller]
    pub fn new() -> Self {
        Self {
            key: Key::here(),
            text: String::new(),
        }
    }

    pub fn text(mut self, text: impl Into<String>) -> Self {
        self.text = text.into();
        self
    }
}

impl RenderOnce for PersonMessage {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self { text, .. } = self;

        div()
            .look(
                Look::new()
                    .bg(theme().foreground.opacity(0.06))
                    .max_w(relative(0.85))
                    .self_end()
                    .rounded(theme().radius_2xl)
                    .rounded_br(theme().radius_md)
                    .px_3p5()
                    .py_2()
                    .text_sm()
                    .line_height(relative(1.625)),
            )
            .child(text)
    }
}

struct WorkingLine {
    key: Key,
    word: String,
}

component!(WorkingLine);

impl WorkingLine {
    #[track_caller]
    pub fn new() -> Self {
        Self {
            key: Key::here(),
            word: String::new(),
        }
    }

    pub fn word(mut self, word: impl Into<String>) -> Self {
        self.word = word.into();
        self
    }
}

impl RenderOnce for WorkingLine {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self { word, .. } = self;

        div()
            .look(
                Look::new()
                    .text_color(theme().muted_foreground)
                    .flex()
                    .h_7()
                    .items_center()
                    .gap_2()
                    .text_size(px(13.0)),
            )
            .child(
                div()
                    .look(
                        Look::new()
                            .bg(theme().primary)
                            .size_1p5()
                            .animate(Animation::Pulse)
                            .rounded_full(),
                    )
                    .data("aria-hidden", true),
            )
            .child(word)
    }
}

struct VersionCard {
    key: Key,
    version: u8,
    is_current: bool,
    on_open: EventHandler<u8>,
}

component!(VersionCard);

impl VersionCard {
    #[track_caller]
    pub fn new() -> Self {
        Self {
            key: Key::here(),
            version: 0,
            is_current: false,
            on_open: Callback::new(|_| {}),
        }
    }

    pub fn version(mut self, version: u8) -> Self {
        self.version = version;
        self
    }

    pub fn is_current(mut self, is_current: bool) -> Self {
        self.is_current = is_current;
        self
    }

    pub fn on_open(mut self, on_open: impl Fn(u8) + 'static) -> Self {
        self.on_open = Callback::new(on_open);
        self
    }
}

impl RenderOnce for VersionCard {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self {
            version,
            is_current,
            on_open,
            ..
        } = self;

        let looks = cn([version_card_look(), current_card_of(is_current)]);

        html::button()
            .look(looks)
            .aria_pressed(is_current)
            .on_click({
                let version = version.clone();
                move |_| on_open.call(version)
            })
            .child(
                div()
                    .look(
                        Look::new()
                            .keycap_3d()
                            .text_color(theme().muted_foreground)
                            .flex()
                            .size_7()
                            .flex_shrink_0()
                            .items_center()
                            .justify_center()
                            .rounded(theme().radius_md),
                    )
                    .data("aria-hidden", true)
                    .child(CodeIcon::new().look(Look::new().size_3p5())),
            )
            .child(
                div()
                    .look(
                        Look::new()
                            .flex()
                            .min_w_0()
                            .flex_col()
                            .line_height(relative(1.25)),
                    )
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .truncate()
                                    .font_family(MONO)
                                    .text_xs()
                                    .line_height(rems(1.0))
                                    .font_weight(FontWeight::MEDIUM),
                            )
                            .child(FILE_NAME),
                    )
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .text_color(theme().muted_foreground)
                                    .text_xs()
                                    .line_height(rems(1.0)),
                            )
                            .child(format!("Version {version}")),
                    ),
            )
    }
}

struct Reply {
    key: Key,
    is_working: bool,
    working_word: String,
    text: &'static str,
    version: u8,
    current_version: u8,
    on_open: EventHandler<u8>,
}

component!(Reply);

impl Reply {
    #[track_caller]
    pub fn new() -> Self {
        Self {
            key: Key::here(),
            is_working: false,
            working_word: String::new(),
            text: "",
            version: 0,
            current_version: 0,
            on_open: Callback::new(|_| {}),
        }
    }

    pub fn is_working(mut self, is_working: bool) -> Self {
        self.is_working = is_working;
        self
    }

    pub fn working_word(mut self, working_word: impl Into<String>) -> Self {
        self.working_word = working_word.into();
        self
    }

    pub fn text(mut self, text: &'static str) -> Self {
        self.text = text;
        self
    }

    pub fn version(mut self, version: u8) -> Self {
        self.version = version;
        self
    }

    pub fn current_version(mut self, current_version: u8) -> Self {
        self.current_version = current_version;
        self
    }

    pub fn on_open(mut self, on_open: impl Fn(u8) + 'static) -> Self {
        self.on_open = Callback::new(on_open);
        self
    }
}

impl RenderOnce for Reply {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self {
            is_working,
            working_word,
            text,
            version,
            current_version,
            on_open,
            ..
        } = self;

        let is_current = version == current_version;

        div()
            .look(Look::new().flex().items_start().gap_2p5())
            .child(assistant_tile())
            .map(|parent| {
                if is_working {
                    return parent.child(WorkingLine::new().word(working_word));
                }
                parent.child(
                    div()
                        .look(
                            Look::new()
                                .flex()
                                .min_w_0()
                                .flex_1()
                                .flex_col()
                                .gap_2p5()
                                .pt_1(),
                        )
                        .child(
                            div()
                                .look(
                                    Look::new()
                                        .text_sm()
                                        .line_height(relative(1.625))
                                        .transition(Moves::OPACITY, 300, Curve::Default)
                                        .starting(|look| look.opacity(0.0)),
                                )
                                .child(text),
                        )
                        .child(
                            VersionCard::new()
                                .version(version)
                                .is_current(is_current)
                                .on_open(move |event| on_open.call(event)),
                        ),
                )
            })
    }
}

pub struct AgentChat02 {
    key: Key,
}

component!(AgentChat02);
ndekoui_gpui::default_new!(AgentChat02);

#[allow(dead_code)]
impl AgentChat02 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for AgentChat02 {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let session = use_session(window, cx, session());
        let timeouts = use_timeouts(window, cx);
        let split = use_signal(window, cx, || DEFAULT_SPLIT);
        let dragged_split = use_signal(window, cx, || None::<f64>);
        let layout = use_signal(window, cx, || None::<FocusHandle>);
        let is_field_mounted = use_signal(window, cx, || false);
        let state = session.state();
        let pressed = session.pressed();
        let is_autoplaying = session.is_autoplaying();
        let is_in_view = session.is_in_view();
        let stage = state.stage;
        let first_ask = state.asks.first().cloned();
        let second_ask = state.asks.get(1).cloned();
        let can_send = can_send_at(stage);
        let can_replay = session.is_finished() && !is_autoplaying;
        let announcement = announcement_of(stage);
        let message = spoken_unless(is_autoplaying, announcement);
        let current_split = split();
        let shown_split = dragged_split().unwrap_or(current_split);
        let split_style = Look::new().var("split", split_value_of(shown_split));
        let is_send_pressed = pressed == Some("send");
        let send_look = pressed_solid_of(is_send_pressed);
        let shown_draft = is_field_mounted().then_some(state.draft.clone());
        let handle_keys = {
            let session = session.clone();
            move |event: KeyDownEvent| {
                if !is_send_key(&event) {
                    return;
                }
                prevent_default();
                session.act(ArtifactAction::Sent);
            }
        };
        let open_version = {
            let session = session.clone();
            move |version: u8| {
                session.act(ArtifactAction::Version(version));
                session.act(ArtifactAction::Sheet(true));
            }
        };
        let apply = {
            let session = session.clone();
            move |_: ()| {
                session.act(ArtifactAction::Applying);
                let applied = {
                    let session = session.clone();
                    move || session.act(ArtifactAction::Applied)
                };
                timeouts.schedule(applied, u64::from(APPLY_MS));
            }
        };
        let change_split = {
            let dragged_split = dragged_split.clone();
            move |next: f64| {
                dragged_split.set(None);
                split.set(next);
            }
        };
        let act = {
            let session = session.clone();
            move |action: ArtifactAction| session.act(action)
        };

        ClockGate::new()
            .is_active(is_in_view)
            .child(
                div()
                    .look(
                        Look::new()
                            .bg(theme().background)
                            .text_color(theme().foreground)
                            .container()
                            .relative()
                            .h(vh(100.0))
                            .min_h(rems(36.0))
                            .w_full()
                            .overflow_hidden(),
                    )
                    .child(
                        html::tag()
                            .look(
                                cn([
                                    split_style,
                                    Look::new()
                                        .mx_auto()
                                        .flex()
                                        .h_full()
                                        .max_w(rems(72.0))
                                        .p_3()
                                        .at_container(px(768.0), |look| look.p_4()),
                                ]),
                            )
                            .on_mounted({
                                let layout = layout.clone();
                                move |event| layout.set(Some(event))
                            })
                            .child(
                                div()
                                    .look(
                                        Look::new()
                                            .flex()
                                            .w_full()
                                            .min_w_0()
                                            .flex_shrink_0()
                                            .flex_col()
                                            .gap_3()
                                            .at_container(
                                                px(768.0),
                                                |look| look.using(|look, vars| look.w(vars.length("split"))),
                                            ),
                                    )
                                    .role(Role::Region)
                                    .aria_label("Conversation")
                                    .child(
                                        div()
                                            .look(
                                                Look::new()
                                                    .flex()
                                                    .h_9()
                                                    .flex_shrink_0()
                                                    .items_center()
                                                    .gap_2p5(),
                                            )
                                            .child(assistant_tile())
                                            .child(
                                                div()
                                                    .look(
                                                        Look::new()
                                                            .flex()
                                                            .min_w_0()
                                                            .flex_1()
                                                            .flex_col()
                                                            .line_height(relative(1.25)),
                                                    )
                                                    .child(
                                                        div()
                                                            .look(
                                                                Look::new()
                                                                    .truncate()
                                                                    .text_sm()
                                                                    .line_height(rems(1.25))
                                                                    .font_weight(FontWeight::MEDIUM),
                                                            )
                                                            .child("Tallis landing page"),
                                                    )
                                                    .child(
                                                        div()
                                                            .look(
                                                                Look::new()
                                                                    .text_color(theme().muted_foreground)
                                                                    .text_xs()
                                                                    .line_height(rems(1.0)),
                                                            )
                                                            .child("Assistant"),
                                                    ),
                                            )
                                            .child(
                                                ReplayButton::new()
                                                    .is_shown(can_replay)
                                                    .on_replay({
                                                        let session = session.clone();
                                                        move |_| session.restart()
                                                    }),
                                            ),
                                    )
                                    .child(
                                        div()
                                            .look(
                                                Look::new()
                                                    .flex()
                                                    .min_h_0()
                                                    .flex_1()
                                                    .flex_col()
                                                    .gap_4()
                                                    .overflow_y_scroll()
                                                    .py_2(),
                                            )
                                            .when(
                                                stage == Stage::Idle,
                                                |parent| {
                                                    parent
                                                        .child(
                                                            div()
                                                                .look(
                                                                    Look::new()
                                                                        .text_color(theme().muted_foreground)
                                                                        .m_auto()
                                                                        .max_w_80()
                                                                        .text_center()
                                                                        .text_size(px(13.0)),
                                                                )
                                                                .child(
                                                                    "Ask for a section. The code is written in the artifact, where you can compare versions and apply one.",
                                                                ),
                                                        )
                                                },
                                            )
                                            .when_some(
                                                first_ask,
                                                |parent, text| parent.child(PersonMessage::new().text(text)),
                                            )
                                            .when(
                                                stage >= Stage::Writing,
                                                |parent| {
                                                    parent
                                                        .child(
                                                            Reply::new()
                                                                .is_working(stage == Stage::Writing)
                                                                .working_word(format!("Writing {FILE_NAME}"))
                                                                .text(FIRST_REPLY)
                                                                .version(1)
                                                                .current_version(state.version)
                                                                .on_open(open_version),
                                                        )
                                                },
                                            )
                                            .when_some(
                                                second_ask,
                                                |parent, text| parent.child(PersonMessage::new().text(text)),
                                            )
                                            .when(
                                                stage >= Stage::Revising,
                                                |parent| {
                                                    parent
                                                        .child(
                                                            Reply::new()
                                                                .is_working(stage == Stage::Revising)
                                                                .working_word("Revising two places")
                                                                .text(SECOND_REPLY)
                                                                .version(2)
                                                                .current_version(state.version)
                                                                .on_open(open_version),
                                                        )
                                                },
                                            ),
                                    )
                                    .child(
                                        div()
                                            .look(composer_look())
                                            .child(
                                                html::textarea()
                                                    .look(textarea_look())
                                                    .when_some(shown_draft, |parent, text| parent.value(text))
                                                    .rows(2)
                                                    .aria_label("Message to the assistant")
                                                    .placeholder(placeholder_of(stage))
                                                    .on_input({
                                                        let session = session.clone();
                                                        move |event| {
                                                            session.act(ArtifactAction::Typed(event.value()))
                                                        }
                                                    })
                                                    .on_key_down(handle_keys)
                                                    .on_mounted(move |_| is_field_mounted.set(true)),
                                            )
                                            .child(
                                                Button::new()
                                                    .look(send_look)
                                                    .r#type("button")
                                                    .size(ButtonSize::Icon)
                                                    .aria_label("Send the message")
                                                    .disabled(!can_send)
                                                    .on_click({
                                                        let session = session.clone();
                                                        move |_| session.act(ArtifactAction::Sent)
                                                    })
                                                    .child(ArrowUpIcon::new()),
                                            ),
                                    ),
                            )
                            .child(
                                ResizeHandle::new(layout)
                                    .split(current_split)
                                    .on_drag(move |next| dragged_split.set(Some(next)))
                                    .on_split_change(change_split),
                            )
                            .child(
                                div()
                                    .look(artifact_aside_look())
                                    .role(Role::Complementary)
                                    .aria_label("Artifact")
                                    .child(
                                        ArtifactPanel::new(state.clone())
                                            .look(Look::new().w_full())
                                            .when_some(
                                                pressed,
                                                |parent, pressed| parent.pressed(pressed),
                                            )
                                            .is_active(is_in_view)
                                            .on_action(act)
                                            .on_apply(apply),
                                    ),
                            ),
                    )
                    .child(
                        InlineSheet::new()
                            .look(
                                Look::new()
                                    .z(10)
                                    .at_container(px(768.0), |look| look.hidden()),
                            )
                            .label("Artifact")
                            .close_label("Close the artifact")
                            .side(InlineSheetSide::Bottom)
                            .closer(InlineSheetCloser::Grip)
                            .is_modal(false)
                            .is_open(state.is_sheet_open)
                            .on_close({
                                let session = session.clone();
                                move |_| session.act(ArtifactAction::Sheet(false))
                            })
                            .panel_look(Look::new().h(relative(0.78)).px_4().pb_4())
                            .child(
                                ArtifactPanel::new(state.clone())
                                    .look(Look::new().flex_1())
                                    .when_some(
                                        pressed,
                                        |parent, pressed| parent.pressed(pressed),
                                    )
                                    .is_active(is_in_view)
                                    .on_action(act)
                                    .on_apply(apply),
                            ),
                    )
                    .child(LiveRegion::new().message(message.to_string()))
                    .child(session.probe()),
            )
    }
}
