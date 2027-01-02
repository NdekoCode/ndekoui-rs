use gpui::Role;
use ndekoui_gpui::html;
use ndekoui_gpui::icons::CodeIcon;
use ndekoui_gpui::prelude::*;

use crate::components::lib::demonstration::pressed_solid_of;
use crate::components::ui::button::ButtonSize;
use crate::components::ui::chat_motion::Swap;
use crate::components::ui::copy_button::CopyButton;
use crate::components::ui::morph_button::{MorphButton, MorphLabels, MorphState};
use crate::components::ui::segments::{Segment, Segments};
use crate::components::ui::streamed_text::use_revealed_count;

use super::data::{CodeLine, DiffKind, FILE_NAME, changes, lines_of, source_of};
use super::session::{ArtifactAction, ArtifactState, ArtifactView, Stage};

const LINE_MS: u32 = 150;

fn keycap_look() -> Look {
    Look::new()
        .keycap_3d()
        .text_color(theme().muted_foreground)
        .flex()
        .size_7()
        .flex_shrink_0()
        .items_center()
        .justify_center()
        .rounded(theme().radius_md)
}

fn rows_look() -> Look {
    Look::new()
        .min_w_fit()
        .py_2()
        .font_family(MONO)
        .text_xs()
        .line_height(rems(1.25))
}

fn row_look() -> Look {
    Look::new().flex().gap_3().px_3()
}

fn version_segments() -> Vec<Segment> {
    vec![Segment::new("v1", "v1"), Segment::new("v2", "v2")]
}

fn view_segments() -> Vec<Segment> {
    vec![
        Segment::new(ArtifactView::Code.value(), "Code"),
        Segment::new(ArtifactView::Changes.value(), "Changes"),
    ]
}

fn is_first_version_key(key: &str) -> bool {
    let first = lines_of(1);
    first.iter().any(|line| line.key == key)
}

fn count_of(kind: DiffKind) -> usize {
    let changes = changes();
    changes.iter().filter(|line| line.kind == kind).count()
}

fn status_of(stage: Stage, version: u8) -> String {
    if stage == Stage::Writing {
        return "Writing".to_string();
    }
    if stage == Stage::Revising {
        return "Revising".to_string();
    }
    format!("Version {version}")
}

fn apply_state_of(apply: MorphState, is_applied_version: bool) -> MorphState {
    if apply == MorphState::Busy {
        return MorphState::Busy;
    }
    if is_applied_version {
        return MorphState::Done;
    }
    MorphState::Idle
}

fn version_of(value: &str) -> u8 {
    if value == "v2" {
        return 2;
    }
    1
}

fn view_of(value: &str) -> ArtifactView {
    if value == ArtifactView::Changes.value() {
        return ArtifactView::Changes;
    }
    ArtifactView::Code
}

fn landing_look_of(is_revised: bool) -> Look {
    if is_revised {
        return Look::new()
            .bg(theme().primary.opacity(0.0))
            .transition(Moves::COLORS, 1000, Curve::Out)
            .starting(|look| look.bg(theme().primary.opacity(0.25)));
    }
    Look::new()
        .transition(Moves::OPACITY, 300, Curve::Default)
        .starting(|look| look.opacity(0.0))
}

fn row_look_of(key: &str, marks_revision: bool) -> Look {
    let is_new = !is_first_version_key(key);
    let is_revised = marks_revision && is_new;
    cn([row_look(), landing_look_of(is_revised)])
}

fn diff_sign_of(kind: DiffKind) -> &'static str {
    match kind {
        DiffKind::Same => " ",
        DiffKind::Added => "+",
        DiffKind::Removed => "-",
    }
}

fn diff_look_of(kind: DiffKind) -> Look {
    match kind {
        DiffKind::Same => Look::new(),
        DiffKind::Added => Look::new().bg(theme().success.opacity(0.1)),
        DiffKind::Removed => Look::new()
            .bg(theme().destructive.opacity(0.1))
            .text_color(theme().muted_foreground)
            .line_through(),
    }
}

fn diff_word_of(kind: DiffKind) -> &'static str {
    match kind {
        DiffKind::Same => "",
        DiffKind::Added => "Added: ",
        DiffKind::Removed => "Removed: ",
    }
}

struct CodeRows {
    key: Key,
    lines: Vec<CodeLine>,
    marks_revision: bool,
}

component!(CodeRows);

impl CodeRows {
    #[track_caller]
    pub fn new(lines: Vec<CodeLine>) -> Self {
        Self {
            key: Key::here(),
            lines,
            marks_revision: false,
        }
    }

    pub fn marks_revision(mut self, marks_revision: bool) -> Self {
        self.marks_revision = marks_revision;
        self
    }
}

impl RenderOnce for CodeRows {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self {
            lines,
            marks_revision,
            ..
        } = self;

        div()
            .look(rows_look())
            .role(Role::List)
            .children(lines.into_iter().enumerate().map(|(index, line)| {
                div()
                    .id(line.key)
                    .look(row_look_of(line.key, marks_revision))
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .text_color(theme().muted_foreground.opacity(0.6))
                                    .w_5()
                                    .flex_shrink_0()
                                    .text_right()
                                    .tabular()
                                    .select_none(),
                            )
                            .child((index + 1).to_string()),
                    )
                    .child(
                        div()
                            .look(cn([
                                Look::new().font_family(MONO),
                                Look::new().whitespace_nowrap(),
                            ]))
                            .child(line.text),
                    )
            }))
    }
}

struct StreamedCode {
    key: Key,
    is_active: bool,
}

component!(StreamedCode);

impl StreamedCode {
    #[track_caller]
    pub fn new() -> Self {
        Self {
            key: Key::here(),
            is_active: false,
        }
    }

    pub fn is_active(mut self, is_active: bool) -> Self {
        self.is_active = is_active;
        self
    }
}

impl RenderOnce for StreamedCode {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self { is_active, .. } = self;

        let mut lines = lines_of(1);
        let count = use_revealed_count(window, cx, lines.len(), is_active, LINE_MS, 1);
        lines.truncate(count);

        CodeRows::new(lines).marks_revision(false)
    }
}

struct ChangeRows {
    key: Key,
}

component!(ChangeRows);

impl ChangeRows {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for ChangeRows {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        div()
            .look(rows_look())
            .role(Role::List)
            .children(changes().into_iter().map(|line| {
                div()
                    .id(line.line.key)
                    .look(cn([row_look(), diff_look_of(line.kind)]))
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .text_color(theme().muted_foreground)
                                    .w_5()
                                    .flex_shrink_0()
                                    .text_center()
                                    .select_none(),
                            )
                            .data("aria-hidden", true)
                            .child(diff_sign_of(line.kind)),
                    )
                    .child(
                        div()
                            .look(Look::new().sr_only())
                            .child(diff_word_of(line.kind)),
                    )
                    .child(
                        div()
                            .look(cn([
                                Look::new().font_family(MONO),
                                Look::new().whitespace_nowrap(),
                            ]))
                            .child(line.line.text),
                    )
            }))
    }
}

pub struct ArtifactPanel {
    key: Key,
    state: ArtifactState,
    pressed: Option<&'static str>,
    is_active: bool,
    on_action: EventHandler<ArtifactAction>,
    on_apply: EventHandler<()>,
    look: Look,
}

component!(ArtifactPanel);

#[allow(dead_code)]
impl ArtifactPanel {
    #[track_caller]
    pub fn new(state: ArtifactState) -> Self {
        Self {
            key: Key::here(),
            state,
            pressed: None,
            is_active: false,
            on_action: Callback::new(|_| {}),
            on_apply: Callback::new(|_| {}),
            look: Look::new(),
        }
    }

    pub fn pressed(mut self, pressed: &'static str) -> Self {
        self.pressed = Some(pressed);
        self
    }

    pub fn is_active(mut self, is_active: bool) -> Self {
        self.is_active = is_active;
        self
    }

    pub fn on_action(mut self, on_action: impl Fn(ArtifactAction) + 'static) -> Self {
        self.on_action = Callback::new(on_action);
        self
    }

    pub fn on_apply(mut self, on_apply: impl Fn(()) + 'static) -> Self {
        self.on_apply = Callback::new(on_apply);
        self
    }

    pub fn look(mut self, look: Look) -> Self {
        self.look = look;
        self
    }
}

impl RenderOnce for ArtifactPanel {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self {
            state,
            pressed,
            is_active,
            on_action,
            on_apply,
            look,
            ..
        } = self;

        let stage = state.stage;
        let version = state.version;
        let is_empty = stage == Stage::Idle;
        let is_writing = stage == Stage::Writing;
        let is_ready = stage >= Stage::Written;
        let has_revision = stage == Stage::Revised;
        let is_changes_view = state.view == ArtifactView::Changes;
        let shows_changes = has_revision && is_changes_view;
        let shows_code = is_ready && !shows_changes;
        let lines = lines_of(version);
        let source = source_of(&lines);
        let status = status_of(stage, version);
        let is_applied_version = state.applied_version == Some(version);
        let apply_state = apply_state_of(state.apply, is_applied_version);
        let is_apply_pressed = pressed == Some("apply");
        let apply_look = pressed_solid_of(is_apply_pressed);
        let version_value = format!("v{version}");
        let view_value = state.view.value();
        let added = count_of(DiffKind::Added);
        let removed = count_of(DiffKind::Removed);
        let looks = cn([Look::new().flex().min_h_0().flex_col().gap_3(), look]);
        let change_version = {
            let on_action = on_action.clone();
            move |value: String| {
                let version = version_of(&value);
                on_action.call(ArtifactAction::Version(version));
            }
        };
        let change_view = move |value: String| {
            let view = view_of(&value);
            on_action.call(ArtifactAction::View(view));
        };

        div()
            .look(looks)
            .child(
                div()
                    .look(Look::new().flex().items_center().gap_2p5())
                    .child(
                        div()
                            .look(keycap_look())
                            .data("aria-hidden", true)
                            .child(CodeIcon::new().look(Look::new().size_3p5())),
                    )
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
                                            .font_family(MONO)
                                            .text_size(px(13.0))
                                            .font_weight(FontWeight::MEDIUM),
                                    )
                                    .child(FILE_NAME),
                            )
                            .when(
                                !is_empty,
                                |parent| {
                                    parent
                                        .child(
                                            Swap::new()
                                                .look(
                                                    Look::new()
                                                        .text_color(theme().muted_foreground)
                                                        .text_xs()
                                                        .line_height(rems(1.0)),
                                                )
                                                .swap_key(status.clone())
                                                .content(move || status.clone()),
                                        )
                                },
                            ),
                    )
                    .when(
                        is_ready,
                        |parent| {
                            parent
                                .child(
                                    CopyButton::new().text(source).label("Copy the code"),
                                )
                                .child(
                                    MorphButton::new()
                                        .look(apply_look)
                                        .r#type("button")
                                        .size(ButtonSize::Sm)
                                        .state(apply_state)
                                        .labels(MorphLabels::new("Apply", "Applying", "Applied"))
                                        .on_click(move |_| on_apply.call(())),
                                )
                        },
                    ),
            )
            .when(
                has_revision,
                |parent| {
                    parent
                        .child(
                            div()
                                .look(Look::new().flex().flex_wrap().items_center().gap_2())
                                .child(
                                    Segments::new()
                                        .label("Version")
                                        .value(version_value)
                                        .segments(version_segments())
                                        .on_value_change(change_version),
                                )
                                .child(
                                    Segments::new()
                                        .label("View")
                                        .value(view_value)
                                        .segments(view_segments())
                                        .on_value_change(change_view),
                                )
                                .child(
                                    html::inline()
                                        .look(
                                            Look::new()
                                                .text_color(theme().muted_foreground)
                                                .ml_auto()
                                                .text_xs()
                                                .line_height(rems(1.0))
                                                .tabular(),
                                        )
                                        .child(
                                            div()
                                                .look(Look::new().text_color(theme().success_foreground))
                                                .child(format!("+{added}")),
                                        )
                                        .child(" ")
                                        .child(
                                            div()
                                                .look(Look::new().text_color(theme().destructive_ink))
                                                .child(format!("-{removed}")),
                                        ),
                                ),
                        )
                },
            )
            .child(
                div()
                    .look(
                        Look::new()
                            .bg(theme().foreground.opacity(0.04))
                            .min_h_0()
                            .flex_1()
                            .overflow_scroll()
                            .rounded(theme().radius_lg),
                    )
                    .when(
                        is_empty,
                        |parent| {
                            parent
                                .child(
                                    div()
                                        .look(
                                            Look::new()
                                                .text_color(theme().muted_foreground)
                                                .p_4()
                                                .text_size(px(13.0)),
                                        )
                                        .child(
                                            "Nothing made yet. Ask for a section and its code is written here.",
                                        ),
                                )
                        },
                    )
                    .when(
                        is_writing,
                        |parent| parent.child(StreamedCode::new().is_active(is_active)),
                    )
                    .when(
                        shows_code,
                        |parent| {
                            parent
                                .child(CodeRows::new(lines).marks_revision(has_revision))
                        },
                    )
                    .when(shows_changes, |parent| parent.child(ChangeRows::new())),
            )
    }
}
