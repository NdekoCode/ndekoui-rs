use gpui::{ClickEvent, Empty, FocusHandle, KeyDownEvent, Role};
use ndekoui_gpui::control::prevent_default;
use ndekoui_gpui::html::{PointerEvent, WebKey};
use ndekoui_gpui::icons::{CheckIcon, FileTextIcon, GripVerticalIcon};
use ndekoui_gpui::motion::{
    EASE_IN_OUT, MeasuredSize, PresenceMotion, PresenceRow, Target, Transition, use_measured_size,
    use_presence, use_row_presence, use_swap,
};
use ndekoui_gpui::prelude::*;
use ndekoui_gpui::{html, page};

use crate::components::hooks::use_timeouts::use_timeouts;
use crate::components::lib::motion_presets::EASE_OUT_STRONG;
use crate::components::ui::animated_size::AnimatedSize;
use crate::components::ui::brand_tile::BrandTileSize;
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::components::ui::chat_motion::{Fold, Swap};
use crate::components::ui::copy_button::CopyButton;
use crate::components::ui::live_region::LiveRegion;
use crate::components::ui::morph_button::{MorphButton, MorphLabels, MorphState};
use crate::components::ui::switch::Switch;
use crate::components::ui::toggle::ToggleSize;
use crate::components::ui::toggle_group::{ToggleGroup, ToggleGroupItem};

use super::parts::lab_tile::LabTile;
use super::parts::labs::LabId;
use super::parts::use_container_width::container_width_of;

const SPLIT_MIN_WIDTH: f64 = 640.0;

const CHAT_MIN_PX: f64 = 200.0;

const PANEL_MIN_PX: f64 = 300.0;

const DEFAULT_PANEL_PERCENT: f64 = 58.0;

const KEY_STEP: f64 = 2.0;

const SHIFT_STEP: f64 = 10.0;

const APPLYING_MS: u64 = 800;

const FALLBACK_WIDTH: f64 = 904.0;

const ROOT_PADDING_PX: f64 = 24.0;

fn thumb_look() -> Look {
    Look::new()
        .bg(theme().card)
        .shadow_css(&[BoxShadow::new(px(0.0), px(1.0), black().opacity(0.08)).blur_radius(px(2.0))])
        .ring(theme().hairline, theme().foreground.opacity(0.1))
        .dark(|look| {
            look.bg(theme().foreground.opacity(0.09))
                .ring_color(theme().foreground.opacity(0.15))
        })
}

fn root_look() -> Look {
    Look::new()
        .bg(theme().card)
        .ring(theme().hairline, theme().border)
        .w_full()
        .max_w(rems(60.0))
        .rounded(theme().radius_xl)
        .p_3()
        .shadow_css(&[BoxShadow::new(px(0.0), px(1.0), black().opacity(0.04)).blur_radius(px(2.0))])
}

fn panel_frame_look() -> Look {
    Look::new()
        .bg(theme().foreground.opacity(0.02))
        .min_h_0()
        .flex_shrink_0()
        .overflow_y_scroll()
        .rounded(theme().radius_lg)
        .p_3()
        .dark(|look| look.bg(theme().foreground.opacity(0.035)))
}

fn content_list_look() -> Look {
    Look::new()
        .bg(theme().foreground.opacity(0.025))
        .flex()
        .flex_col()
        .rounded(theme().radius_lg)
        .p_2()
        .dark(|look| look.bg(theme().foreground.opacity(0.04)))
}

fn line_look() -> Look {
    Look::new()
        .flex()
        .gap_2()
        .rounded(theme().radius_md)
        .px_1p5()
        .py_0p5()
}

fn gutter_mark_look() -> Look {
    Look::new()
        .w_3()
        .flex_shrink_0()
        .text_center()
        .font_family(MONO)
        .text_xs()
        .line_height(rems(1.5))
}

fn chat_column_look() -> Look {
    Look::new().flex().min_w_0().flex_col().gap_3()
}

fn user_bubble_look() -> Look {
    Look::new()
        .bg(theme().foreground.opacity(0.05))
        .max_w(relative(0.9))
        .rounded(theme().radius_xl)
        .px_3()
        .py_1p5()
        .text_size(px(13.0))
        .line_height(relative(1.625))
        .dark(|look| look.bg(theme().foreground.opacity(0.07)))
}

fn chip_look() -> Look {
    Look::new()
        .flex()
        .h_7()
        .w_fit()
        .max_w_full()
        .cursor_pointer()
        .items_center()
        .gap_1p5()
        .rounded(theme().radius_lg)
        .px_2()
        .text_xs()
        .line_height(rems(1.0))
        .transition(Moves::COLORS, 150, Curve::Default)
        .focus_visible(|look| look.ring(px(3.0), theme().ring.opacity(0.25)))
}

fn handle_look() -> Look {
    Look::new()
        .group("handle")
        .relative()
        .flex()
        .w_3()
        .flex_shrink_0()
        .cursor_col_resize()
        .items_center()
        .justify_center()
        .rounded_full()
        .focus_visible(|look| look.ring(px(3.0), theme().ring.opacity(0.25)))
}

fn handle_line_look() -> Look {
    Look::new()
        .bg(theme().border)
        .absolute()
        .top_2()
        .bottom_2()
        .w_px()
        .transition(Moves::COLORS, 150, Curve::Default)
        .group_hover("handle", |look| look.bg(theme().foreground.opacity(0.25)))
}

fn handle_grip_look() -> Look {
    Look::new()
        .keycap_3d()
        .text_color(theme().muted_foreground)
        .relative()
        .flex()
        .h_7()
        .w_3p5()
        .items_center()
        .justify_center()
        .rounded_full()
        .transition(Moves::MOVE, 150, Curve::OutStrong)
}

const TITLE: &str = "pallet-fee-notice.md";

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct ArtifactVersion {
    id: &'static str,
    label: &'static str,
    lines: &'static [&'static str],
}

const VERSIONS: [ArtifactVersion; 3] = [
    ArtifactVersion {
        id: "v1",
        label: "v1",
        lines: &[
            "# A new pallet fee from 1 October",
            "Dear customer,",
            "From 1 October, Brightmoor bills bulk orders a flat fee of 18.40 EUR per pallet.",
            "This replaces the tiered pricing that applied to all orders until now.",
            "We made this change to keep bulk pricing simple and predictable.",
            "If you have questions, reply to this email or call your account manager.",
            "The Brightmoor team",
        ],
    },
    ArtifactVersion {
        id: "v2",
        label: "v2",
        lines: &[
            "# A new pallet fee from 1 October",
            "Dear customer,",
            "From 1 October, orders of 40 pallets or more are billed a flat 18.40 EUR per pallet.",
            "Orders under 40 pallets keep the tiered rate, from 15.90 EUR.",
            "Questions? Reply to this email or call your account manager.",
            "The Brightmoor team",
        ],
    },
    ArtifactVersion {
        id: "v3",
        label: "v3",
        lines: &[
            "# A new pallet fee from 1 October",
            "Dear customer,",
            "As announced on 2 September, orders of 40 pallets or more are billed a flat 18.40 EUR per pallet from 1 October.",
            "Orders under 40 pallets keep the tiered rate, from 15.90 EUR.",
            "Questions? Reply to this email or call your account manager.",
            "The Brightmoor team",
        ],
    },
];

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct ChatTurn {
    id: &'static str,
    text: &'static str,
    version_id: Option<&'static str>,
}

const TURNS: [ChatTurn; 6] = [
    ChatTurn {
        id: "ask-1",
        text: "Draft a short notice for customers about the pallet fee change.",
        version_id: None,
    },
    ChatTurn {
        id: "draft-1",
        text: "Here is a first draft.",
        version_id: Some("v1"),
    },
    ChatTurn {
        id: "ask-2",
        text: "Shorter, and say which orders keep the old rate.",
        version_id: None,
    },
    ChatTurn {
        id: "draft-2",
        text: "Shorter now, and it names the orders that keep the tiers.",
        version_id: Some("v2"),
    },
    ChatTurn {
        id: "ask-3",
        text: "Mention when we announced it.",
        version_id: None,
    },
    ChatTurn {
        id: "draft-3",
        text: "Added the announcement date to the first line.",
        version_id: Some("v3"),
    },
];

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum LineKind {
    Same,
    Added,
    Removed,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct DiffLine {
    kind: LineKind,
    text: &'static str,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct PanelContent {
    version: ArtifactVersion,
    previous: Option<ArtifactVersion>,
    is_diffing: bool,
}

#[derive(Clone, Copy, Debug, PartialEq)]
struct Bounds {
    min: f64,
    max: f64,
}

const CONTENT_TRANSITION: Transition = Transition::tween(0.2, EASE_OUT_STRONG);

const FADE_TRANSITION: Transition = Transition::tween(0.15, EASE_IN_OUT);

const CONTENT_SWAP: PresenceMotion = PresenceMotion {
    initial: Target {
        opacity: Some(0.0),
        blur: Some(2.0),
        ..Target::NONE
    },
    animate: Target {
        opacity: Some(1.0),
        blur: Some(0.0),
        ..Target::NONE
    },
    exit: Target {
        opacity: Some(0.0),
        blur: Some(2.0),
        ..Target::NONE
    },
    transition: CONTENT_TRANSITION,
    delay: 0.0,
    exit_transition: CONTENT_TRANSITION,
    exit_delay: 0.0,
};

const CONTENT_FADE: PresenceMotion = PresenceMotion {
    initial: Target {
        opacity: Some(0.0),
        ..Target::NONE
    },
    animate: Target {
        opacity: Some(1.0),
        ..Target::NONE
    },
    exit: Target {
        opacity: Some(0.0),
        ..Target::NONE
    },
    transition: FADE_TRANSITION,
    delay: 0.0,
    exit_transition: FADE_TRANSITION,
    exit_delay: 0.0,
};

const CHECK_POP: PresenceMotion = PresenceMotion {
    initial: Target {
        opacity: Some(0.0),
        scale: Some(0.6),
        ..Target::NONE
    },
    animate: Target {
        opacity: Some(1.0),
        scale: Some(1.0),
        ..Target::NONE
    },
    exit: Target {
        opacity: Some(0.0),
        scale: Some(0.6),
        ..Target::NONE
    },
    transition: FADE_TRANSITION,
    delay: 0.0,
    exit_transition: FADE_TRANSITION,
    exit_delay: 0.0,
};

fn content_motion_of(should_reduce_motion: bool) -> PresenceMotion {
    if should_reduce_motion {
        return CONTENT_FADE;
    }
    CONTENT_SWAP
}

fn diff_line(kind: LineKind, text: &'static str) -> DiffLine {
    DiffLine { kind, text }
}

fn common_lengths(before: &[&str], after: &[&str]) -> Vec<Vec<usize>> {
    let width = after.len() + 1;
    let height = before.len() + 1;
    let mut table = vec![vec![0; width]; height];
    for row in (0..before.len()).rev() {
        for column in (0..after.len()).rev() {
            let is_same = before[row] == after[column];
            if is_same {
                let diagonal = table[row + 1][column + 1];
                table[row][column] = diagonal + 1;
                continue;
            }
            let below = table[row + 1][column];
            let right = table[row][column + 1];
            table[row][column] = below.max(right);
        }
    }
    table
}

fn line_diff_of(before: &[&'static str], after: &[&'static str]) -> Vec<DiffLine> {
    let table = common_lengths(before, after);
    let mut lines = Vec::new();
    let mut row = 0;
    let mut column = 0;
    while row < before.len() && column < after.len() {
        let is_same = before[row] == after[column];
        if is_same {
            lines.push(diff_line(LineKind::Same, after[column]));
            row += 1;
            column += 1;
            continue;
        }
        let kept_by_removing = table[row + 1][column];
        let kept_by_adding = table[row][column + 1];
        let removes_first = kept_by_removing >= kept_by_adding;
        if removes_first {
            lines.push(diff_line(LineKind::Removed, before[row]));
            row += 1;
            continue;
        }
        lines.push(diff_line(LineKind::Added, after[column]));
        column += 1;
    }
    while row < before.len() {
        lines.push(diff_line(LineKind::Removed, before[row]));
        row += 1;
    }
    while column < after.len() {
        lines.push(diff_line(LineKind::Added, after[column]));
        column += 1;
    }
    lines
}

fn plain_lines_of(version: ArtifactVersion) -> Vec<DiffLine> {
    let texts = version.lines.iter().copied();
    let lines = texts.map(|text| diff_line(LineKind::Same, text));
    lines.collect()
}

fn lines_of(content: PanelContent) -> Vec<DiffLine> {
    if !content.is_diffing {
        return plain_lines_of(content.version);
    }
    let Some(previous) = content.previous else {
        return plain_lines_of(content.version);
    };
    line_diff_of(previous.lines, content.version.lines)
}

fn heading_text_of(text: &'static str) -> Option<&'static str> {
    let rest = text.strip_prefix('#')?;
    let trimmed = rest.trim_start();
    let has_space = trimmed.len() < rest.len();
    if !has_space {
        return None;
    }
    Some(trimmed)
}

fn line_tone_of(kind: LineKind) -> Look {
    match kind {
        LineKind::Same => Look::new(),
        LineKind::Added => Look::new().bg(theme().success.opacity(0.1)),
        LineKind::Removed => Look::new()
            .text_color(theme().muted_foreground)
            .line_through()
            .text_decoration_color(theme().muted_foreground.opacity(0.6)),
    }
}

fn gutter_of(kind: LineKind) -> &'static str {
    match kind {
        LineKind::Same => "",
        LineKind::Added => "+",
        LineKind::Removed => "−",
    }
}

fn gutter_tone_of(kind: LineKind) -> Look {
    match kind {
        LineKind::Same => Look::new(),
        LineKind::Added => Look::new().text_color(theme().success_foreground),
        LineKind::Removed => Look::new().text_color(theme().destructive_ink),
    }
}

fn spoken_kind_of(kind: LineKind) -> &'static str {
    match kind {
        LineKind::Same => "",
        LineKind::Added => "Added: ",
        LineKind::Removed => "Removed: ",
    }
}

fn apply_state_of(
    version_id: &str,
    applied_id: Option<&str>,
    applying_id: Option<&str>,
) -> MorphState {
    if applying_id == Some(version_id) {
        return MorphState::Busy;
    }
    if applied_id == Some(version_id) {
        return MorphState::Done;
    }
    MorphState::Idle
}

fn version_index_of(id: &str) -> Option<usize> {
    VERSIONS.iter().position(|version| version.id == id)
}

fn version_of(id: &str) -> Option<ArtifactVersion> {
    VERSIONS.into_iter().find(|version| version.id == id)
}

fn version_at(index: Option<usize>) -> ArtifactVersion {
    let found = index.and_then(|index| VERSIONS.get(index));
    found.copied().unwrap_or(VERSIONS[0])
}

fn previous_of(index: Option<usize>) -> Option<ArtifactVersion> {
    let index = index?;
    let before = index.checked_sub(1)?;
    VERSIONS.get(before).copied()
}

fn content_key_of(content: &PanelContent) -> String {
    let id = content.version.id;
    let is_diffing = content.is_diffing;
    format!("{id}-{is_diffing}")
}

fn version_label_of(version: ArtifactVersion, is_applied: bool) -> String {
    let label = version.label;
    if is_applied {
        return format!("{label}, applied");
    }
    label.to_string()
}

fn version_label_for(version_id: &'static str) -> &'static str {
    let found = version_of(version_id);
    found.map_or(version_id, |version| version.label)
}

fn bounds_of(width: f64) -> Bounds {
    let safe_width = width.max(1.0);
    let panel_min = PANEL_MIN_PX / safe_width * 100.0;
    let chat_min = CHAT_MIN_PX / safe_width * 100.0;
    let panel_max = 100.0 - chat_min;
    let min = panel_min.ceil();
    let max = panel_max.floor();
    let kept_max = max.max(min);
    Bounds { min, max: kept_max }
}

fn clamp_percent(percent: f64, bounds: Bounds) -> f64 {
    let capped = bounds.max.min(percent);
    bounds.min.max(capped)
}

fn step_of(is_shift: bool) -> f64 {
    if is_shift {
        return SHIFT_STEP;
    }
    KEY_STEP
}

fn key_target_of(key: &WebKey, percent: f64, step: f64, bounds: Bounds) -> Option<f64> {
    match key {
        WebKey::ArrowLeft => Some(percent + step),
        WebKey::ArrowRight => Some(percent - step),
        WebKey::Home => Some(bounds.min),
        WebKey::End => Some(bounds.max),
        _ => None,
    }
}

fn content_width_of(size: Option<MeasuredSize>) -> f64 {
    let border_width = container_width_of(size, FALLBACK_WIDTH);
    border_width - ROOT_PADDING_PX
}

fn chip_tone_of(is_open: bool) -> Look {
    if is_open {
        return Look::new()
            .bg(theme().primary.opacity(0.1))
            .text_color(theme().primary_ink);
    }
    Look::new()
        .bg(theme().foreground.opacity(0.05))
        .hover(|look| look.bg(theme().foreground.opacity(0.08)))
}

fn sheet_label_of(is_open: bool) -> &'static str {
    if is_open {
        return "Hide artifact";
    }
    "Show artifact"
}

fn dragging_look_of(is_dragging: bool, base: Look, dragging: Look) -> Look {
    if is_dragging {
        return cn([base, dragging]);
    }
    base
}

fn showing_notice_of(version_id: &'static str) -> String {
    let label = version_label_for(version_id);
    format!("Showing {label}")
}

fn shows_changes_notice_of(shows_changes: bool) -> String {
    if shows_changes {
        return "Changes against the previous version are marked".to_string();
    }
    "Changes hidden".to_string()
}

async fn share_of(split: Option<FocusHandle>, client_x: f64) -> Option<f64> {
    let split = split?;
    let rect = page::rect_of(&split).ok()?;
    let right = rect.origin.x + rect.size.width;
    let from_right = right - client_x;
    let share = from_right / rect.size.width * 100.0;
    Some(share)
}

struct DocumentLine {
    key: Key,
    line: DiffLine,
    shows_gutter: bool,
}

component!(DocumentLine);

impl DocumentLine {
    #[track_caller]
    pub fn new(line: DiffLine) -> Self {
        Self {
            key: Key::here(),
            line,
            shows_gutter: false,
        }
    }

    pub fn shows_gutter(mut self, shows_gutter: bool) -> Self {
        self.shows_gutter = shows_gutter;
        self
    }
}

impl RenderOnce for DocumentLine {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self {
            line, shows_gutter, ..
        } = self;

        let tone = line_tone_of(line.kind);
        let own_line_look = cn([line_look(), tone]);
        let gutter_tone = gutter_tone_of(line.kind);
        let gutter_look = cn([gutter_mark_look(), gutter_tone]);
        let gutter = gutter_of(line.kind);
        let spoken = spoken_kind_of(line.kind);
        let heading = heading_text_of(line.text);
        let is_plain = heading.is_none();
        div()
            .look(own_line_look)
            .when(shows_gutter, |parent| {
                parent.child(
                    div()
                        .look(gutter_look)
                        .data("aria-hidden", true)
                        .child(gutter),
                )
            })
            .child(div().look(Look::new().sr_only()).child(spoken))
            .when_some(heading, |parent, heading| {
                parent.child(
                    div()
                        .look(
                            Look::new()
                                .min_w_0()
                                .text_size(px(15.0))
                                .line_height(rems(1.5))
                                .font_weight(FontWeight::SEMIBOLD)
                                .balance(),
                        )
                        .child(heading),
                )
            })
            .when(is_plain, |parent| {
                parent.child(
                    div()
                        .look(
                            Look::new()
                                .min_w_0()
                                .text_size(px(13.0))
                                .line_height(rems(1.5)),
                        )
                        .child(line.text),
                )
            })
    }
}

struct DocumentLines {
    key: Key,
    content: PanelContent,
    presence: PresenceRow,
    reduces_motion: bool,
}

component!(DocumentLines);

impl DocumentLines {
    #[track_caller]
    pub fn new(content: PanelContent, presence: PresenceRow) -> Self {
        Self {
            key: Key::here(),
            content,
            presence,
            reduces_motion: false,
        }
    }

    pub fn reduces_motion(mut self, reduces_motion: bool) -> Self {
        self.reduces_motion = reduces_motion;
        self
    }
}

impl RenderOnce for DocumentLines {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            content,
            presence,
            reduces_motion,
            ..
        } = self;

        let motion = content_motion_of(reduces_motion);
        let presence = use_row_presence(window, cx, presence, motion);
        let lines = lines_of(content);
        let shows_gutter = content.is_diffing;
        div()
            .look(cn([content_list_look(), presence.look()]))
            .role(Role::List)
            .children(lines.into_iter().enumerate().map(|(index, line)| {
                DocumentLine::new(line)
                    .key(index)
                    .shows_gutter(shows_gutter)
            }))
            .carried(presence)
    }
}

struct AppliedCheck {
    key: Key,
    is_applied: bool,
}

component!(AppliedCheck);

impl AppliedCheck {
    #[track_caller]
    pub fn new() -> Self {
        Self {
            key: Key::here(),
            is_applied: false,
        }
    }

    pub fn is_applied(mut self, is_applied: bool) -> Self {
        self.is_applied = is_applied;
        self
    }
}

impl RenderOnce for AppliedCheck {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self { is_applied, .. } = self;

        let presence = use_presence(window, cx, is_applied, CHECK_POP);
        if presence.is_mounted() {
            div()
                .look(cn([
                    Look::new().text_color(theme().success_foreground).flex(),
                    presence.look(),
                ]))
                .child(
                    CheckIcon::new()
                        .look(Look::new().size_3())
                        .stroke_width(2.5),
                )
                .carried(presence)
                .into_any_element()
        } else {
            Empty.into_any_element()
        }
    }
}

#[allow(dead_code)]
struct ArtifactPanel {
    key: Key,
    id: String,
    version_id: &'static str,
    on_version_change: EventHandler<&'static str>,
    applied_id: Option<&'static str>,
    applying_id: Option<&'static str>,
    on_apply: EventHandler<&'static str>,
    shows_changes: bool,
    on_shows_changes_change: EventHandler<bool>,
}

component!(ArtifactPanel);

#[allow(dead_code)]
impl ArtifactPanel {
    #[track_caller]
    pub fn new() -> Self {
        Self {
            key: Key::here(),
            id: String::new(),
            version_id: "",
            on_version_change: Callback::new(|_| {}),
            applied_id: None,
            applying_id: None,
            on_apply: Callback::new(|_| {}),
            shows_changes: false,
            on_shows_changes_change: Callback::new(|_| {}),
        }
    }

    pub fn id(mut self, id: impl Into<String>) -> Self {
        self.id = id.into();
        self
    }

    pub fn version_id(mut self, version_id: &'static str) -> Self {
        self.version_id = version_id;
        self
    }

    pub fn on_version_change(mut self, on_version_change: impl Fn(&'static str) + 'static) -> Self {
        self.on_version_change = Callback::new(on_version_change);
        self
    }

    pub fn applied_id(mut self, applied_id: Option<&'static str>) -> Self {
        self.applied_id = applied_id;
        self
    }

    pub fn applying_id(mut self, applying_id: Option<&'static str>) -> Self {
        self.applying_id = applying_id;
        self
    }

    pub fn on_apply(mut self, on_apply: impl Fn(&'static str) + 'static) -> Self {
        self.on_apply = Callback::new(on_apply);
        self
    }

    pub fn shows_changes(mut self, shows_changes: bool) -> Self {
        self.shows_changes = shows_changes;
        self
    }

    pub fn on_shows_changes_change(
        mut self,
        on_shows_changes_change: impl Fn(bool) + 'static,
    ) -> Self {
        self.on_shows_changes_change = Callback::new(on_shows_changes_change);
        self
    }
}

impl RenderOnce for ArtifactPanel {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            version_id,
            on_version_change,
            applied_id,
            applying_id,
            on_apply,
            shows_changes,
            on_shows_changes_change,
            ..
        } = self;

        let should_reduce_motion = use_prefers_reduced_motion(window, cx);
        let reduces_motion = should_reduce_motion();
        let index = version_index_of(version_id);
        let version = version_at(index);
        let previous = previous_of(index);
        let has_previous = previous.is_some();
        let is_diffing = shows_changes && has_previous;
        let content = PanelContent {
            version,
            previous,
            is_diffing,
        };
        let documents = use_swap(window, cx, &content, content_key_of);
        let rows = documents.rows();
        let apply_state = apply_state_of(version.id, applied_id, applying_id);
        let copy_text = version.lines.join("\n");
        let label = version.label;
        let copy_label = format!("Copy {label}");
        let section_label = format!("{TITLE}, {label}");
        let pressed_values = vec![version.id.to_string()];
        let change_version = move |values: Vec<String>| {
            let Some(next) = values.first() else {
                return;
            };
            let Some(found) = version_of(next) else {
                return;
            };
            on_version_change.call(found.id);
        };
        let apply = move |_: ClickEvent| on_apply.call(version.id);
        let is_switch_disabled = !has_previous;
        div()
            .look(Look::new().flex().min_w_0().flex_col().gap_3())
            .role(Role::Region)
            .aria_label(section_label)
            .child(
                div()
                    .look(Look::new().flex().flex_col().gap_2p5())
                    .child(
                        div()
                            .look(Look::new().flex().min_w_0().items_center().gap_2())
                            .child(
                                div()
                                    .look(
                                        Look::new()
                                            .keycap_3d()
                                            .text_color(theme().muted_foreground)
                                            .flex()
                                            .size_6()
                                            .flex_shrink_0()
                                            .items_center()
                                            .justify_center()
                                            .rounded(theme().radius_md),
                                    )
                                    .child(FileTextIcon::new().look(Look::new().size_3p5())),
                            )
                            .child(
                                div()
                                    .look(
                                        Look::new()
                                            .min_w_0()
                                            .flex_1()
                                            .truncate()
                                            .font_family(MONO)
                                            .text_size(px(13.0)),
                                    )
                                    .child(TITLE),
                            )
                            .child(CopyButton::new().text(copy_text).label(copy_label))
                            .child(
                                MorphButton::new()
                                    .r#type("button")
                                    .size(ButtonSize::Sm)
                                    .state(apply_state)
                                    .labels(MorphLabels::new("Apply", "Applying", "Applied"))
                                    .on_click(apply),
                            ),
                    )
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .flex()
                                    .flex_wrap()
                                    .items_center()
                                    .justify_between()
                                    .gap_2(),
                            )
                            .child(
                                ToggleGroup::new()
                                    .look(
                                        Look::new()
                                            .bg(theme().foreground.opacity(0.05))
                                            .rounded(theme().radius_lg)
                                            .p_0p5(),
                                    )
                                    .aria_label("Versions")
                                    .value(pressed_values)
                                    .on_value_change(change_version)
                                    .travel(true)
                                    .size(ToggleSize::Sm)
                                    .indicator_look(thumb_look())
                                    .children(VERSIONS.into_iter().map(|candidate| {
                                        VersionItem::new(candidate)
                                            .key(candidate.id)
                                            .applied_id(applied_id)
                                    })),
                            )
                            .child(
                                html::label()
                                    .look(
                                        Look::new()
                                            .text_color(theme().muted_foreground)
                                            .flex()
                                            .cursor_pointer()
                                            .items_center()
                                            .gap_2()
                                            .text_xs()
                                            .line_height(rems(1.0)),
                                    )
                                    .child("Changes")
                                    .child(
                                        Switch::new()
                                            .checked(is_diffing)
                                            .disabled(is_switch_disabled)
                                            .on_checked_change(move |event| {
                                                on_shows_changes_change.call(event)
                                            }),
                                    ),
                            ),
                    ),
            )
            .child(
                AnimatedSize::new().child(div().look(Look::new().relative()).children(
                    rows.into_iter().map(|row| {
                        DocumentLines::new(row.item, row.presence)
                            .key(row.key.clone())
                            .reduces_motion(reduces_motion)
                    }),
                )),
            )
            .when(!has_previous, |parent| {
                parent.child(
                    div()
                        .look(
                            Look::new()
                                .text_color(theme().muted_foreground)
                                .text_xs()
                                .line_height(rems(1.0)),
                        )
                        .child("The first version has nothing to compare with"),
                )
            })
    }
}

struct VersionItem {
    key: Key,
    version: ArtifactVersion,
    applied_id: Option<&'static str>,
}

component!(VersionItem);

impl VersionItem {
    #[track_caller]
    pub fn new(version: ArtifactVersion) -> Self {
        Self {
            key: Key::here(),
            version,
            applied_id: None,
        }
    }

    pub fn applied_id(mut self, applied_id: Option<&'static str>) -> Self {
        self.applied_id = applied_id;
        self
    }
}

impl RenderOnce for VersionItem {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self {
            version,
            applied_id,
            ..
        } = self;

        let is_applied = applied_id == Some(version.id);
        let label = version_label_of(version, is_applied);
        ToggleGroupItem::new()
            .look(
                Look::new()
                    .h_6()
                    .gap_1()
                    .rounded(theme().radius_md)
                    .px_2p5()
                    .text_xs()
                    .line_height(rems(1.0)),
            )
            .value(version.id)
            .aria_label(label)
            .child(version.label)
            .child(AppliedCheck::new().is_applied(is_applied))
    }
}

struct TurnRow {
    key: Key,
    turn: ChatTurn,
    version_id: &'static str,
    on_open_version: EventHandler<&'static str>,
}

component!(TurnRow);

impl TurnRow {
    #[track_caller]
    pub fn new(turn: ChatTurn) -> Self {
        Self {
            key: Key::here(),
            turn,
            version_id: "",
            on_open_version: Callback::new(|_| {}),
        }
    }

    pub fn version_id(mut self, version_id: &'static str) -> Self {
        self.version_id = version_id;
        self
    }

    pub fn on_open_version(mut self, on_open_version: impl Fn(&'static str) + 'static) -> Self {
        self.on_open_version = Callback::new(on_open_version);
        self
    }
}

impl RenderOnce for TurnRow {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self {
            turn,
            version_id,
            on_open_version,
            ..
        } = self;

        let Some(turn_version_id) = turn.version_id else {
            return div()
                .look(Look::new().flex().justify_end())
                .child(div().look(user_bubble_look()).child(turn.text))
                .into_any_element();
        };
        let version = version_of(turn_version_id);
        let is_open = version_id == turn_version_id;
        let pressed = is_open.to_string();
        let tone = chip_tone_of(is_open);
        let own_chip_look = cn([chip_look(), tone]);
        div()
            .look(Look::new().flex().items_start().gap_2())
            .child(
                LabTile::new(LabId::Anthropic)
                    .look(Look::new().mt_1())
                    .size(BrandTileSize::Sm),
            )
            .child(
                div()
                    .look(Look::new().flex().min_w_0().flex_col().gap_1p5())
                    .child(
                        div()
                            .look(Look::new().text_size(px(13.0)).line_height(relative(1.625)))
                            .child(turn.text),
                    )
                    .when_some(version, |parent, version| {
                        parent.child(
                            html::button()
                                .look(own_chip_look)
                                .aria_pressed(pressed == "true")
                                .on_click({
                                    let version = version.clone();
                                    move |_| on_open_version.call(version.id)
                                })
                                .child(
                                    FileTextIcon::new()
                                        .look(Look::new().size_3p5().flex_shrink_0()),
                                )
                                .child(
                                    div()
                                        .look(Look::new().min_w_0().truncate().font_family(MONO))
                                        .child(TITLE),
                                )
                                .child(
                                    div()
                                        .look(
                                            Look::new()
                                                .text_color(theme().muted_foreground)
                                                .flex_shrink_0(),
                                        )
                                        .child(version.label),
                                ),
                        )
                    }),
            )
            .into_any_element()
    }
}

struct ChatColumn {
    key: Key,
    version_id: &'static str,
    on_open_version: EventHandler<&'static str>,
    look: Look,
}

component!(ChatColumn);

impl ChatColumn {
    #[track_caller]
    pub fn new() -> Self {
        Self {
            key: Key::here(),
            version_id: "",
            on_open_version: Callback::new(|_| {}),
            look: Look::new(),
        }
    }

    pub fn version_id(mut self, version_id: &'static str) -> Self {
        self.version_id = version_id;
        self
    }

    pub fn on_open_version(mut self, on_open_version: impl Fn(&'static str) + 'static) -> Self {
        self.on_open_version = Callback::new(on_open_version);
        self
    }

    pub fn look(mut self, look: Look) -> Self {
        self.look = look;
        self
    }
}

impl RenderOnce for ChatColumn {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self {
            version_id,
            on_open_version,
            look,
            ..
        } = self;

        let looks = cn([chat_column_look(), look]);
        div()
            .look(looks)
            .role(Role::List)
            .aria_label("Conversation")
            .children(TURNS.into_iter().map(|turn| {
                TurnRow::new(turn)
                    .key(turn.id)
                    .version_id(version_id)
                    .on_open_version({
                        let on_open_version = on_open_version.clone();
                        move |event| on_open_version.call(event)
                    })
            }))
    }
}

#[allow(dead_code)]
struct ResizeHandle {
    key: Key,
    percent: f64,
    bounds: Bounds,
    panel_id: String,
    is_dragging: bool,
    on_resize: EventHandler<f64>,
    on_resize_end: EventHandler<()>,
    on_drag_start: EventHandler<()>,
    on_drag_move: EventHandler<f64>,
    on_reset: EventHandler<()>,
}

component!(ResizeHandle);

#[allow(dead_code)]
impl ResizeHandle {
    #[track_caller]
    pub fn new(bounds: Bounds) -> Self {
        Self {
            key: Key::here(),
            percent: 0.0,
            bounds,
            panel_id: String::new(),
            is_dragging: false,
            on_resize: Callback::new(|_| {}),
            on_resize_end: Callback::new(|_| {}),
            on_drag_start: Callback::new(|_| {}),
            on_drag_move: Callback::new(|_| {}),
            on_reset: Callback::new(|_| {}),
        }
    }

    pub fn percent(mut self, percent: f64) -> Self {
        self.percent = percent;
        self
    }

    pub fn panel_id(mut self, panel_id: impl Into<String>) -> Self {
        self.panel_id = panel_id.into();
        self
    }

    pub fn is_dragging(mut self, is_dragging: bool) -> Self {
        self.is_dragging = is_dragging;
        self
    }

    pub fn on_resize(mut self, on_resize: impl Fn(f64) + 'static) -> Self {
        self.on_resize = Callback::new(on_resize);
        self
    }

    pub fn on_resize_end(mut self, on_resize_end: impl Fn(()) + 'static) -> Self {
        self.on_resize_end = Callback::new(on_resize_end);
        self
    }

    pub fn on_drag_start(mut self, on_drag_start: impl Fn(()) + 'static) -> Self {
        self.on_drag_start = Callback::new(on_drag_start);
        self
    }

    pub fn on_drag_move(mut self, on_drag_move: impl Fn(f64) + 'static) -> Self {
        self.on_drag_move = Callback::new(on_drag_move);
        self
    }

    pub fn on_reset(mut self, on_reset: impl Fn(()) + 'static) -> Self {
        self.on_reset = Callback::new(on_reset);
        self
    }
}

impl RenderOnce for ResizeHandle {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self {
            percent,
            bounds,
            is_dragging,
            on_resize,
            on_resize_end,
            on_drag_start,
            on_drag_move,
            on_reset,
            ..
        } = self;

        let value = percent.round();
        let value_text = format!("Artifact panel {value}% wide");
        let own_line_look = dragging_look_of(
            is_dragging,
            handle_line_look(),
            Look::new().bg(theme().primary),
        );
        let grip_look = dragging_look_of(is_dragging, handle_grip_look(), Look::new().scale(1.1));
        let handle_keys = {
            let bounds = bounds.clone();
            move |event: KeyDownEvent| {
                let modifiers = event.keystroke.modifiers;
                let is_shift = modifiers.shift;
                let step = step_of(is_shift);
                let key = html::key_of(&event);
                let target = key_target_of(&key, percent, step, bounds);
                let Some(target) = target else {
                    return;
                };
                prevent_default();
                on_resize.call(target);
            }
        };
        let start_drag = move |_| on_drag_start.call(());
        let move_drag = move |event: PointerEvent| {
            if !is_dragging {
                return;
            }
            let client_x = event.client_coordinates().x;
            on_drag_move.call(client_x);
        };
        let end_drag = {
            let on_resize_end = on_resize_end.clone();
            move |_| on_resize_end.call(())
        };
        html::tag()
            .look(handle_look())
            .role(Role::Splitter)
            .tabindex(0)
            .aria_orientation(gpui::Orientation::Vertical)
            .aria_label("Resize the artifact panel")
            .aria_numeric_value(value)
            .aria_min_numeric_value(bounds.min)
            .aria_max_numeric_value(bounds.max)
            .aria_value(value_text)
            .on_key_down(handle_keys)
            .on_key_up(move |_| on_resize_end.call(()))
            .captures_pointer(true)
            .on_pointer_down(start_drag)
            .on_pointer_move(move_drag)
            .on_pointer_up(end_drag)
            .on_double_click(move |_| on_reset.call(()))
            .child(div().look(own_line_look).data("aria-hidden", true))
            .child(
                div()
                    .look(grip_look)
                    .data("aria-hidden", true)
                    .child(GripVerticalIcon::new().look(Look::new().size_3())),
            )
    }
}

pub struct Answer06 {
    key: Key,
}

component!(Answer06);
ndekoui_gpui::default_new!(Answer06);

#[allow(dead_code)]
impl Answer06 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for Answer06 {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let version_id = use_signal(window, cx, || "v3");
        let shows_changes = use_signal(window, cx, || true);
        let applied_id = use_signal(window, cx, || None::<&'static str>);
        let applying_id = use_signal(window, cx, || None::<&'static str>);
        let panel_percent = use_signal(window, cx, || DEFAULT_PANEL_PERCENT);
        let is_dragging = use_signal(window, cx, || false);
        let is_sheet_open = use_signal(window, cx, || false);
        let notice = use_signal(window, cx, String::new);
        let split = use_signal(window, cx, || None::<FocusHandle>);
        let root = use_measured_size(window, cx);
        let panel_id = use_id(window, cx);
        let timeouts = use_timeouts(window, cx);
        let width = content_width_of(root.size());
        let is_split = width >= SPLIT_MIN_WIDTH;
        let bounds = bounds_of(width);
        let percent = clamp_percent(panel_percent(), bounds);
        let panel_style = Look::new().w(relative(percent as f32 / 100.0));
        let own_root_look = dragging_look_of(is_dragging(), root_look(), Look::new().select_none());
        let current_version_id = version_id();
        let current_applied_id = applied_id();
        let current_applying_id = applying_id();
        let current_shows_changes = shows_changes();
        let is_open = is_sheet_open();
        let sheet_label = sheet_label_of(is_open);
        let sheet_expanded = is_open.to_string();
        let open_version = {
            let is_sheet_open = is_sheet_open.clone();
            let notice = notice.clone();
            let version_id = version_id.clone();
            move |next_id: &'static str| {
                version_id.set(next_id);
                is_sheet_open.set(true);
                let message = showing_notice_of(next_id);
                notice.set(message);
            }
        };
        let change_version = {
            let notice = notice.clone();
            move |next_id: &'static str| {
                version_id.set(next_id);
                let message = showing_notice_of(next_id);
                notice.set(message);
            }
        };
        let change_shows_changes = {
            let notice = notice.clone();
            move |next: bool| {
                shows_changes.set(next);
                let message = shows_changes_notice_of(next);
                notice.set(message);
            }
        };
        let apply = {
            let notice = notice.clone();
            move |next_id: &'static str| {
                applying_id.set(Some(next_id));
                let finish = {
                    let applied_id = applied_id.clone();
                    let applying_id = applying_id.clone();
                    let notice = notice.clone();
                    move || {
                        applying_id.set(None);
                        applied_id.set(Some(next_id));
                        let label = version_label_for(next_id);
                        notice.set(format!("Applied {label}"));
                    }
                };
                timeouts.schedule(finish, APPLYING_MS);
            }
        };
        let resize = {
            let bounds = bounds.clone();
            let panel_percent = panel_percent.clone();
            move |next: f64| {
                let clamped = clamp_percent(next, bounds);
                panel_percent.set(clamped);
            }
        };
        let start_drag = {
            let is_dragging = is_dragging.clone();
            move |_: ()| is_dragging.set(true)
        };
        let move_drag = {
            let bounds = bounds.clone();
            let panel_percent = panel_percent.clone();
            let split = split.clone();
            move |client_x: f64| {
                let element = split.cloned();
                spawn({
                    let bounds = bounds.clone();
                    let panel_percent = panel_percent.clone();
                    async move {
                        let share = share_of(element, client_x).await;
                        let Some(share) = share else {
                            return;
                        };
                        let clamped = clamp_percent(share, bounds);
                        panel_percent.set(clamped);
                    }
                });
            }
        };
        let end_resize = {
            let is_dragging = is_dragging.clone();
            let notice = notice.clone();
            let percent = percent.clone();
            move |_: ()| {
                is_dragging.set(false);
                let rounded = percent.round();
                notice.set(format!("Artifact panel {rounded}% wide"));
            }
        };
        let reset_size = {
            let bounds = bounds.clone();
            move |_: ()| {
                let clamped = clamp_percent(DEFAULT_PANEL_PERCENT, bounds);
                panel_percent.set(clamped);
            }
        };
        let toggle_sheet = move |_: ClickEvent| {
            let was_open = is_sheet_open();
            is_sheet_open.set(!was_open);
        };
        let split_panel_id = panel_id.clone();
        let handle_panel_id = panel_id.clone();
        let sheet_panel_id = panel_id.clone();
        div()
            .look(own_root_look)
            .when(is_split, |parent| {
                parent.child(
                    html::tag()
                        .look(Look::new().flex().h(rems(28.0)).gap_1())
                        .on_mounted(move |event| split.set(Some(event)))
                        .child(
                            ChatColumn::new()
                                .look(Look::new().min_h_0().flex_1().overflow_y_scroll().p_2())
                                .version_id(current_version_id)
                                .on_open_version(open_version),
                        )
                        .child(
                            ResizeHandle::new(bounds)
                                .percent(percent)
                                .panel_id(handle_panel_id)
                                .is_dragging(is_dragging())
                                .on_resize(resize)
                                .on_resize_end(end_resize)
                                .on_drag_start(start_drag)
                                .on_drag_move(move_drag)
                                .on_reset(reset_size),
                        )
                        .child(
                            div().look(cn([panel_style, panel_frame_look()])).child(
                                ArtifactPanel::new()
                                    .id(split_panel_id)
                                    .version_id(current_version_id)
                                    .on_version_change(change_version)
                                    .applied_id(current_applied_id)
                                    .applying_id(current_applying_id)
                                    .on_apply(apply)
                                    .shows_changes(current_shows_changes)
                                    .on_shows_changes_change(change_shows_changes),
                            ),
                        ),
                )
            })
            .when(!is_split, |parent| {
                parent.child(
                    div()
                        .look(Look::new().flex().flex_col().gap_3())
                        .child(
                            ChatColumn::new()
                                .look(Look::new().p_1())
                                .version_id(current_version_id)
                                .on_open_version(open_version),
                        )
                        .child(
                            Button::new()
                                .look(Look::new().self_center())
                                .r#type("button")
                                .variant(ButtonVariant::Outline)
                                .size(ButtonSize::Sm)
                                .aria_expanded(sheet_expanded == "true")
                                .on_click(toggle_sheet)
                                .child(FileTextIcon::new())
                                .child(
                                    Swap::new()
                                        .swap_key(sheet_label)
                                        .content(move || sheet_label),
                                ),
                        )
                        .child(
                            Fold::new().open(is_open).child(
                                div()
                                    .look(
                                        Look::new()
                                            .surface_raised()
                                            .flex()
                                            .flex_col()
                                            .gap_3()
                                            .rounded(theme().radius_2xl)
                                            .p_3()
                                            .pt_2(),
                                    )
                                    .child(
                                        div()
                                            .look(
                                                Look::new()
                                                    .bg(theme().foreground.opacity(0.15))
                                                    .mx_auto()
                                                    .h_1()
                                                    .w_9()
                                                    .rounded_full(),
                                            )
                                            .data("aria-hidden", true),
                                    )
                                    .child(
                                        ArtifactPanel::new()
                                            .id(sheet_panel_id)
                                            .version_id(current_version_id)
                                            .on_version_change(change_version)
                                            .applied_id(current_applied_id)
                                            .applying_id(current_applying_id)
                                            .on_apply(apply)
                                            .shows_changes(current_shows_changes)
                                            .on_shows_changes_change(change_shows_changes),
                                    ),
                            ),
                        ),
                )
            })
            .child(LiveRegion::new().message(notice()))
            .child(root.probe())
    }
}
