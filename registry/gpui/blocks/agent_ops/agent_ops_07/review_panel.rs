use gpui::{FocusHandle, Role};
use ndekoui_gpui::drawing::{RenderRoots, Roots, roots};
use ndekoui_gpui::icons::{CircleCheckIcon, CircleXIcon, LoaderIcon, XIcon};
use ndekoui_gpui::prelude::*;
use ndekoui_gpui::{html, page, paint};

use crate::components::hooks::use_timeouts::use_timeouts;
use crate::components::lib::demonstration::pressed_solid_of;
use crate::components::ui::animated_size::AnimatedSize;
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::components::ui::chat_motion::{Fold, Swap};
use crate::components::ui::inline_sheet::{InlineSheet, InlineSheetCloser, InlineSheetSide};
use crate::components::ui::morph_button::{MorphButton, MorphLabels, MorphState};

use super::data::{SAMPLES, Sample};
use super::session::{BuilderState, PublishStatus, SampleStatus, can_publish, changes_of};

const CHECK_PATH: &str = "M5 10.4 8.6 14 15 6.6";

const SETTLE_MS: u64 = 300;

const DRAW_MS: u64 = 500;
const DRAW_DELAY_MS: u64 = 120;

fn sample_word_look() -> Look {
    Look::new()
        .flex_shrink_0()
        .text_xs()
        .line_height(rems(1.25))
        .transition(Moves::COLORS, 200, Curve::Default)
}

fn failed_note_look() -> Look {
    Look::new()
        .bg(theme().destructive.opacity(0.1))
        .rounded(theme().radius_lg)
        .p_3()
        .text_size(px(13.0))
        .line_height(relative(1.625))
}

fn change_dot_look() -> Look {
    Look::new()
        .bg(theme().foreground.opacity(0.3))
        .mt_2()
        .size_1()
        .flex_shrink_0()
        .rounded_full()
}

fn live_title_look() -> Look {
    Look::new()
        .text_lg()
        .line_height(relative(1.25))
        .font_weight(FontWeight::SEMIBOLD)
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Phase {
    Waiting,
    Moving,
    Done,
}

fn mark_style_of(phase: Phase, should_reduce_motion: bool) -> Look {
    match (phase, should_reduce_motion) {
        (Phase::Waiting, false) => Look::new().opacity(0.0).scale(1.04),
        (Phase::Waiting, true) => Look::new().opacity(0.0),
        (Phase::Moving, _) => Look::new().opacity(1.0).scale(1.0).transition(
            Moves::OPACITY | Moves::MOVE,
            SETTLE_MS,
            Curve::OutStrong,
        ),
        (Phase::Done, _) => Look::new().opacity(1.0),
    }
}

fn hidden_share_of(phase: Phase, should_reduce_motion: bool) -> f32 {
    let is_waiting = phase == Phase::Waiting;
    let is_undrawn = is_waiting && !should_reduce_motion;
    if is_undrawn {
        return 1.0;
    }
    0.0
}

fn stroke_look_of(phase: Phase, should_reduce_motion: bool) -> Look {
    let hidden_share = hidden_share_of(phase, should_reduce_motion);
    let look = Look::new()
        .stroke_dash(&[1.0, 2.0])
        .stroke_offset(hidden_share);
    let is_moving = phase == Phase::Moving;
    if !is_moving {
        return look;
    }
    look.transition(Moves::SIZE, DRAW_MS, Curve::OutStrong)
        .transition_delay(DRAW_DELAY_MS)
}

fn sample_word_of(status: SampleStatus) -> &'static str {
    match status {
        SampleStatus::Queued => "Queued",
        SampleStatus::Running => "Running",
        SampleStatus::Pass => "Passed",
        SampleStatus::Fail => "Failed",
    }
}

fn sample_tone_of(status: SampleStatus) -> Look {
    match status {
        SampleStatus::Queued => Look::new().text_color(theme().muted_foreground),
        SampleStatus::Running => Look::new().text_color(theme().muted_foreground),
        SampleStatus::Pass => Look::new().text_color(theme().success_foreground),
        SampleStatus::Fail => Look::new().text_color(theme().destructive_ink),
    }
}

fn sample_key_of(status: SampleStatus) -> &'static str {
    match status {
        SampleStatus::Queued => "queued",
        SampleStatus::Running => "running",
        SampleStatus::Pass => "pass",
        SampleStatus::Fail => "fail",
    }
}

fn publish_state_of(publish: PublishStatus) -> MorphState {
    match publish {
        PublishStatus::Idle => MorphState::Idle,
        PublishStatus::Pending => MorphState::Busy,
        PublishStatus::Failed => MorphState::Idle,
        PublishStatus::Done => MorphState::Done,
    }
}

fn idle_label_of(publish: PublishStatus, version: u32) -> String {
    if publish == PublishStatus::Failed {
        return String::from("Retry");
    }
    format!("Publish version {version}")
}

fn publish_labels_of(publish: PublishStatus, next_version: u32) -> MorphLabels {
    let idle = idle_label_of(publish, next_version);
    MorphLabels::new(idle, "Publishing", "Published")
}

fn sample_glyph_of(status: SampleStatus) -> AnyElement {
    match status {
        SampleStatus::Queued => div()
            .look(
                Look::new()
                    .bg(theme().muted_foreground.opacity(0.4))
                    .m_auto()
                    .size_1p5()
                    .rounded_full(),
            )
            .into_any_element(),
        SampleStatus::Running => LoaderIcon::new()
            .look(
                Look::new()
                    .text_color(theme().muted_foreground)
                    .size_4()
                    .animate(Animation::Spin),
            )
            .into_any_element(),
        SampleStatus::Pass => CircleCheckIcon::new()
            .look(Look::new().text_color(theme().success_foreground).size_4())
            .into_any_element(),
        SampleStatus::Fail => CircleXIcon::new()
            .look(Look::new().text_color(theme().destructive_ink).size_4())
            .into_any_element(),
    }
}

struct SampleMark {
    key: Key,
    status: SampleStatus,
}

component!(SampleMark);

impl SampleMark {
    #[track_caller]
    pub fn new(status: SampleStatus) -> Self {
        Self {
            key: Key::here(),
            status,
        }
    }
}

impl RenderOnce for SampleMark {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self { status, .. } = self;

        Swap::new()
            .look(Look::new().size_4().flex_shrink_0())
            .swap_key(sample_key_of(status))
            .content(move || sample_glyph_of(status))
    }
}

struct SampleRow {
    key: Key,
    sample: Sample,
    status: SampleStatus,
}

component!(SampleRow);

impl SampleRow {
    #[track_caller]
    pub fn new(sample: Sample, status: SampleStatus) -> Self {
        Self {
            key: Key::here(),
            sample,
            status,
        }
    }
}

impl RenderOnce for SampleRow {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self { sample, status, .. } = self;

        let has_failed = status == SampleStatus::Fail;
        let word_look = cn([sample_word_look(), sample_tone_of(status)]);
        let word = sample_word_of(status);

        div()
            .look(Look::new().flex().items_start().gap_2p5().py_1p5())
            .child(
                div()
                    .look(Look::new().flex().h_5().items_center())
                    .child(SampleMark::new(status)),
            )
            .child(
                div()
                    .look(Look::new().flex().min_w_0().flex_1().flex_col())
                    .child(
                        div()
                            .look(Look::new().text_size(px(13.0)).line_height(rems(1.25)))
                            .child(sample.prompt),
                    )
                    .child(
                        Fold::new().open(has_failed).child(
                            div()
                                .look(
                                    Look::new()
                                        .text_color(theme().destructive_ink)
                                        .text_xs()
                                        .line_height(rems(1.0)),
                                )
                                .child(sample.failure),
                        ),
                    ),
            )
            .child(
                div().look(word_look).child(
                    Swap::new()
                        .swap_key(sample_key_of(status))
                        .content(move || word),
                ),
            )
    }
}

struct LiveMark {
    key: Key,
}

component!(LiveMark);

impl LiveMark {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for LiveMark {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let should_reduce_motion = use_prefers_reduced_motion(window, cx);
        let phase = use_signal(window, cx, || Phase::Waiting);
        let element = use_signal(window, cx, || None::<FocusHandle>);
        let timeouts = use_timeouts(window, cx);
        use_effect(window, cx, {
            let element = element.clone();
            let phase = phase.clone();
            move || {
                let Some(mounted) = element() else {
                    return;
                };
                let is_waiting = *phase.peek() == Phase::Waiting;
                if !is_waiting {
                    return;
                }
                let phase = phase;
                spawn({
                    let timeouts = timeouts.clone();
                    async move {
                        let _ = page::rect_of(&mounted);
                        phase.set(Phase::Moving);
                        let moves_ms = DRAW_DELAY_MS + DRAW_MS;
                        timeouts.schedule(move || phase.set(Phase::Done), moves_ms);
                    }
                });
            }
        });
        let reduce = should_reduce_motion();
        let current = phase();
        let mark_style = mark_style_of(current, reduce);
        let stroke_look = stroke_look_of(current, reduce);

        html::tag()
            .look(cn([
                mark_style,
                Look::new()
                    .bg(theme().success.opacity(0.1))
                    .text_color(theme().success_foreground)
                    .flex()
                    .size_10()
                    .items_center()
                    .justify_center()
                    .rounded_full(),
            ]))
            .data("aria-hidden", true)
            .on_mounted(move |event| element.set(Some(event)))
            .child(
                paint::vector(20.0, 20.0).look(Look::new().size_5()).shape(
                    paint::path(CHECK_PATH)
                        .look(cn([
                            Look::new().stroke_width(px(1.75)),
                            Look::new().using(|look, vars| look.stroke(vars.current())),
                            stroke_look,
                        ]))
                        .attribute("fill", "none")
                        .attribute("stroke-linecap", "round")
                        .attribute("stroke-linejoin", "round")
                        .attribute("pathLength", "1"),
                ),
            )
    }
}

#[allow(dead_code)]
struct LiveNote {
    key: Key,
    title_id: String,
    live_version: u32,
    on_close: EventHandler<()>,
}

component!(LiveNote);

#[allow(dead_code)]
impl LiveNote {
    #[track_caller]
    pub fn new() -> Self {
        Self {
            key: Key::here(),
            title_id: String::new(),
            live_version: 0,
            on_close: Callback::new(|_| {}),
        }
    }

    pub fn title_id(mut self, title_id: impl Into<String>) -> Self {
        self.title_id = title_id.into();
        self
    }

    pub fn live_version(mut self, live_version: u32) -> Self {
        self.live_version = live_version;
        self
    }

    pub fn on_close(mut self, on_close: impl Fn(()) + 'static) -> Self {
        self.on_close = Callback::new(on_close);
        self
    }
}

impl RenderOnce for LiveNote {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self {
            live_version,
            on_close,
            ..
        } = self;

        div()
            .look(Look::new().flex().flex_col().items_start().gap_3())
            .child(LiveMark::new())
            .child(
                div()
                    .look(Look::new().flex().flex_col().gap_1())
                    .child(
                        div()
                            .look(live_title_look())
                            .child(format!("Version {live_version} is live")),
                    )
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .text_color(theme().muted_foreground)
                                    .text_size(px(13.0)),
                            )
                            .child(
                                "Every new conversation uses it. The version before it is kept for a rollback.",
                            ),
                    ),
            )
            .child(
                Button::new()
                    .look(Look::new().self_end())
                    .r#type("button")
                    .data("review-first", true)
                    .on_click(move |_| on_close.call(()))
                    .child("Done"),
            )
    }
}

#[allow(dead_code)]
struct DraftReview {
    key: Key,
    title_id: String,
    state: BuilderState,
    pressed: Option<&'static str>,
    on_publish: EventHandler<()>,
    on_close: EventHandler<()>,
}

roots!(DraftReview);

#[allow(dead_code)]
impl DraftReview {
    #[track_caller]
    pub fn new(state: BuilderState) -> Self {
        Self {
            key: Key::here(),
            title_id: String::new(),
            state,
            pressed: None,
            on_publish: Callback::new(|_| {}),
            on_close: Callback::new(|_| {}),
        }
    }

    pub fn title_id(mut self, title_id: impl Into<String>) -> Self {
        self.title_id = title_id.into();
        self
    }

    pub fn pressed(mut self, pressed: Option<&'static str>) -> Self {
        self.pressed = pressed;
        self
    }

    pub fn on_publish(mut self, on_publish: impl Fn(()) + 'static) -> Self {
        self.on_publish = Callback::new(on_publish);
        self
    }

    pub fn on_close(mut self, on_close: impl Fn(()) + 'static) -> Self {
        self.on_close = Callback::new(on_close);
        self
    }
}

impl RenderRoots for DraftReview {
    fn render_roots(self, _: &mut Window, _: &mut App) -> Roots {
        let Self {
            state,
            pressed,
            on_publish,
            on_close,
            ..
        } = self;

        let live_version = state.live_version;
        let next_version = live_version + 1;
        let changes = changes_of(&state);
        let has_no_changes = changes.is_empty();
        let is_pending = state.publish == PublishStatus::Pending;
        let has_failed = state.publish == PublishStatus::Failed;
        let cannot_publish = !can_publish(&state);
        let morph_state = publish_state_of(state.publish);
        let labels = publish_labels_of(state.publish, next_version);
        let is_publish_pressed = pressed == Some("publish");
        let publish_look = pressed_solid_of(is_publish_pressed);
        let rows = SAMPLES.iter().zip(state.samples);

        Roots::new()
            .child(
                div()
                    .look(Look::new().flex().flex_col().gap_1p5().pr_8())
                    .child(
                        div()
                            .look(live_title_look())
                            .child(format!("Publish version {next_version}")),
                    )
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .text_color(theme().muted_foreground)
                                    .text_size(px(13.0)),
                            )
                            .child(
                                format!(
                                    "Version {live_version} keeps answering until this one is live."
                                ),
                            ),
                    ),
            )
            .child(
                div()
                    .look(Look::new().flex().flex_col().gap_1p5())
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .text_color(theme().muted_foreground)
                                    .text_xs()
                                    .line_height(rems(1.0)),
                            )
                            .child(format!("Changed since version {live_version}")),
                    )
                    .when(
                        has_no_changes,
                        |parent| {
                            parent
                                .child(
                                    div()
                                        .look(Look::new().text_size(px(13.0)))
                                        .child("Nothing changed, so there is nothing to publish"),
                                )
                        },
                    )
                    .child(
                        div()
                            .look(Look::new().flex().flex_col().gap_1())
                            .role(Role::List)
                            .children(
                                changes
                                    .into_iter()
                                    .map(|change| {
                                        div()
                                            .id(change.clone())
                                            .look(Look::new().flex().gap_2().text_size(px(13.0)))
                                            .child(
                                                div().look(change_dot_look()).data("aria-hidden", true),
                                            )
                                            .child(change)
                                    }),
                            ),
                    ),
            )
            .child(
                div()
                    .look(Look::new().flex().flex_col().gap_1())
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .text_color(theme().muted_foreground)
                                    .text_xs()
                                    .line_height(rems(1.0)),
                            )
                            .child("Sample prompts"),
                    )
                    .child(
                        div()
                            .look(Look::new().flex().flex_col())
                            .role(Role::List)
                            .children(
                                rows
                                    .map(|(sample, status)| {
                                        SampleRow::new(*sample, status).key(sample.prompt)
                                    }),
                            ),
                    ),
            )
            .child(
                div()
                    .child(
                        Fold::new()
                            .open(has_failed)
                            .child(
                                div()
                                    .look(failed_note_look())
                                    .child(
                                        div()
                                            .look(
                                                Look::new()
                                                    .text_color(theme().destructive_ink)
                                                    .font_weight(FontWeight::MEDIUM),
                                            )
                                            .child("Publishing failed."),
                                    )
                                    .child(
                                        format!(
                                            " The service did not answer in time. Version {live_version} is still live and nothing changed."
                                        ),
                                    ),
                            ),
                    ),
            )
            .child(
                div()
                    .look(
                        Look::new()
                            .flex()
                            .flex_col_reverse()
                            .gap_2()
                            .at_container(
                                px(384.0),
                                |look| look.flex_row().justify_end(),
                            ),
                    )
                    .child(
                        Button::new()
                            .r#type("button")
                            .variant(ButtonVariant::Ghost)
                            .disabled(is_pending)
                            .on_click(move |_| on_close.call(()))
                            .child("Cancel"),
                    )
                    .child(
                        MorphButton::new()
                            .look(publish_look)
                            .r#type("button")
                            .data("review-first", true)
                            .state(morph_state)
                            .labels(labels)
                            .disabled(cannot_publish)
                            .on_click(move |_| on_publish.call(())),
                    ),
            )
    }
}

pub struct ReviewPanel {
    key: Key,
    state: BuilderState,
    pressed: Option<&'static str>,
    on_publish: EventHandler<()>,
    on_close: EventHandler<()>,
}

component!(ReviewPanel);

#[allow(dead_code)]
impl ReviewPanel {
    #[track_caller]
    pub fn new(state: BuilderState) -> Self {
        Self {
            key: Key::here(),
            state,
            pressed: None,
            on_publish: Callback::new(|_| {}),
            on_close: Callback::new(|_| {}),
        }
    }

    pub fn pressed(mut self, pressed: Option<&'static str>) -> Self {
        self.pressed = pressed;
        self
    }

    pub fn on_publish(mut self, on_publish: impl Fn(()) + 'static) -> Self {
        self.on_publish = Callback::new(on_publish);
        self
    }

    pub fn on_close(mut self, on_close: impl Fn(()) + 'static) -> Self {
        self.on_close = Callback::new(on_close);
        self
    }
}

impl RenderOnce for ReviewPanel {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            state,
            pressed,
            on_publish,
            on_close,
            ..
        } = self;

        let title_id = use_id(window, cx);
        let labelled_by = title_id.clone();
        let is_open = state.is_review_open;
        let is_live = state.publish == PublishStatus::Done;
        let is_pending = state.publish == PublishStatus::Pending;
        let live_version = state.live_version;

        InlineSheet::new()
            .labelled_by(labelled_by)
            .close_label("Close the review")
            .side(InlineSheetSide::Center)
            .closer(InlineSheetCloser::None)
            .is_open(is_open)
            .panel_look(Look::new().text_color(theme().card_foreground).p_6())
            .on_close({
                let on_close = on_close.clone();
                move |event| on_close.call(event)
            })
            .child(
                AnimatedSize::new()
                    .content_look(Look::new().flex().flex_col().gap_4())
                    .when(is_live, |parent| {
                        parent.child(
                            LiveNote::new()
                                .title_id(title_id.clone())
                                .live_version(live_version)
                                .on_close({
                                    let on_close = on_close.clone();
                                    move |event| on_close.call(event)
                                }),
                        )
                    })
                    .when(!is_live, |parent| {
                        parent.children(
                            DraftReview::new(state.clone())
                                .title_id(title_id.clone())
                                .pressed(pressed)
                                .on_publish(move |event| on_publish.call(event))
                                .on_close({
                                    let on_close = on_close.clone();
                                    move |event| on_close.call(event)
                                })
                                .roots(window, cx),
                        )
                    }),
            )
            .when(!is_live, |parent| {
                parent.child(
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
                        .disabled(is_pending)
                        .on_click(move |_| on_close.call(()))
                        .child(XIcon::new()),
                )
            })
    }
}
