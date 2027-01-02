use gpui::Role;
use ndekoui_gpui::css::css_color;
use ndekoui_gpui::html;
use ndekoui_gpui::icons::{ChevronDownIcon, FileIcon, XIcon};
use ndekoui_gpui::motion::{
    PresenceMode, PresenceMotion, PresenceRow, use_presence_list, use_row_presence,
};
use ndekoui_gpui::prelude::*;

use crate::components::hooks::use_kept_height::use_kept_height;
use crate::components::lib::agent_run::format_tokens;
use crate::components::lib::demonstration::spoken_unless;
use crate::components::lib::motion_presets::row_presence_of;
use crate::components::ui::chat_motion::Fold;
use crate::components::ui::live_duration::ClockGate;
use crate::components::ui::live_region::LiveRegion;
use crate::components::ui::replay_button::ReplayButton;

use super::parts::compact_offer::{CompactOffer, context_announcement_of};
use super::parts::context::{
    Compaction, ContextBudget, ContextItem, ContextPart, ContextPartId, foldable_tokens_of,
    free_tokens_of, level_of, percent_of, reserve_style, share_of, used_tokens_of,
};
use super::parts::context_header::ContextHeader;
use super::parts::token_count::TokenCount;
use super::parts::use_context_demo::{CompactStatus, filling_session, use_context_session};

#[derive(Clone, Copy, Debug, PartialEq)]
struct BarSegment {
    id: ContextPartId,
    start: f64,
    share: f64,
}

const BAR_ORDER: [ContextPartId; 5] = [
    ContextPartId::System,
    ContextPartId::Tools,
    ContextPartId::Files,
    ContextPartId::Summary,
    ContextPartId::Conversation,
];

const PAINT_ORDER: [ContextPartId; 5] = [
    ContextPartId::System,
    ContextPartId::Tools,
    ContextPartId::Files,
    ContextPartId::Conversation,
    ContextPartId::Summary,
];

fn painted_look() -> Look {
    Look::new()
        .absolute()
        .inset_0()
        .origin(0.0, 0.5)
        .transition(Moves::MOVE, 500, Curve::OutStrong)
        .motion_reduce(|look| look.no_transition())
}

fn gap_look() -> Look {
    Look::new()
        .absolute()
        .inset_0()
        .transition(Moves::MOVE, 500, Curve::OutStrong)
        .motion_reduce(|look| look.no_transition())
}

fn files_toggle_look() -> Look {
    Look::new()
        .flex()
        .h_8()
        .w_full()
        .cursor_pointer()
        .items_center()
        .gap_2p5()
        .rounded(theme().radius_md)
        .px_2()
        .text_left()
        .text_size(px(13.0))
        .hover(|look| look.bg(theme().foreground.opacity(0.03)))
        .focus_visible(|look| look.ring(px(3.0), theme().ring.opacity(0.25)))
}

fn remove_button_look() -> Look {
    Look::new()
        .text_color(theme().muted_foreground)
        .flex()
        .size_6()
        .cursor_pointer()
        .items_center()
        .justify_center()
        .rounded(theme().radius_md)
        .hover(|look| {
            look.text_color(theme().foreground)
                .bg(theme().foreground.opacity(0.05))
        })
        .focus_visible(|look| look.ring(px(3.0), theme().ring.opacity(0.25)))
        .active(|look| look.scale(0.97))
}

fn chevron_look() -> Look {
    Look::new()
        .text_color(theme().muted_foreground)
        .size_4()
        .flex_shrink_0()
        .transition(Moves::MOVE, 200, Curve::OutStrong)
}

fn chevron_turn_of(is_open: bool) -> Look {
    if is_open {
        return Look::new().rotate(180.0);
    }
    Look::new().rotate(0.0)
}

fn tokens_of_part(budget: &ContextBudget, id: ContextPartId) -> f64 {
    let part = budget.parts.iter().find(|candidate| candidate.id == id);
    part.map_or(0.0, |part| part.tokens)
}

fn segments_of(budget: &ContextBudget) -> Vec<BarSegment> {
    let mut segments = Vec::new();
    let mut start = 0.0;
    for id in BAR_ORDER {
        let tokens = tokens_of_part(budget, id);
        let share = share_of(tokens, budget);
        segments.push(BarSegment { id, start, share });
        start += share;
    }
    segments
}

fn with_folding(segments: Vec<BarSegment>, folding_share: f64) -> Vec<BarSegment> {
    let folded = segments.into_iter().map(|segment| {
        if segment.id != ContextPartId::Summary {
            return segment;
        }
        BarSegment {
            share: segment.share + folding_share,
            ..segment
        }
    });
    folded.collect()
}

fn folding_share_of(budget: &ContextBudget, compact_status: CompactStatus) -> f64 {
    if compact_status != CompactStatus::Compacting {
        return 0.0;
    }
    let folding = foldable_tokens_of(budget);
    share_of(folding, budget)
}

fn bar_segments_of(budget: &ContextBudget, compact_status: CompactStatus) -> Vec<BarSegment> {
    let folding_share = folding_share_of(budget, compact_status);
    let laid_out = segments_of(budget);
    with_folding(laid_out, folding_share)
}

fn painted_segments_of(segments: &[BarSegment]) -> Vec<BarSegment> {
    let mut painted = Vec::new();
    for id in PAINT_ORDER {
        let segment = segments.iter().find(|candidate| candidate.id == id);
        if let Some(segment) = segment {
            painted.push(*segment);
        }
    }
    painted
}

fn filled_segments_of(segments: &[BarSegment]) -> Vec<BarSegment> {
    let filled = segments.iter().filter(|segment| segment.share > 0.0);
    filled.copied().collect()
}

fn segment_style_of(segment: BarSegment) -> Look {
    let fill = segment.id.fill();
    Look::new()
        .bg(css_color(fill))
        .translate_x(relative(segment.start as f32))
        .scale_x(segment.share as f32)
}

fn gap_style_of(segment: BarSegment) -> Look {
    let end = segment.start + segment.share;
    Look::new().translate_x(relative(end as f32))
}

fn spoken_usage_of(budget: &ContextBudget) -> String {
    let used = used_tokens_of(budget);
    let level = level_of(budget);
    let used_text = format_tokens(used);
    let limit_text = format_tokens(budget.limit);
    let word = level.word();
    format!("{used_text} of {limit_text} tokens used, {word}")
}

fn reserve_bar_style_of(budget: &ContextBudget) -> Look {
    let percent = percent_of(budget.reserve, budget);
    let look = reserve_style();
    cn([look, Look::new().w(relative((percent / 100.0) as f32))])
}

fn part_key_of(part: &ContextPart) -> &'static str {
    part.id.key()
}

fn file_key_of(file: &ContextItem) -> String {
    file.id.clone()
}

struct PartDot {
    key: Key,
    fill: &'static str,
}

component!(PartDot);

impl PartDot {
    #[track_caller]
    pub fn new() -> Self {
        Self {
            key: Key::here(),
            fill: "",
        }
    }

    pub fn fill(mut self, fill: &'static str) -> Self {
        self.fill = fill;
        self
    }
}

impl RenderOnce for PartDot {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self { fill, .. } = self;

        div()
            .look(cn([
                Look::new().size_2().flex_shrink_0().rounded_full(),
                Look::new().bg(css_color(fill)),
            ]))
            .data("aria-hidden", true)
    }
}

struct SegmentBar {
    key: Key,
    budget: ContextBudget,
    compact_status: CompactStatus,
}

component!(SegmentBar);

impl SegmentBar {
    #[track_caller]
    pub fn new(budget: ContextBudget, compact_status: CompactStatus) -> Self {
        Self {
            key: Key::here(),
            budget,
            compact_status,
        }
    }
}

impl RenderOnce for SegmentBar {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self {
            budget,
            compact_status,
            ..
        } = self;

        let used = used_tokens_of(&budget);
        let spoken = spoken_usage_of(&budget);
        let segments = bar_segments_of(&budget, compact_status);
        let painted = painted_segments_of(&segments);
        let filled = filled_segments_of(&segments);
        let reserve_bar_style = reserve_bar_style_of(&budget);
        div()
            .look(
                Look::new()
                    .bg(theme().foreground.opacity(0.05))
                    .relative()
                    .h_3()
                    .overflow_hidden()
                    .rounded_full(),
            )
            .role(Role::Meter)
            .aria_label("Context used")
            .aria_min_numeric_value(0f64)
            .aria_max_numeric_value(budget.limit)
            .aria_numeric_value(used)
            .aria_value(spoken)
            .children(painted.into_iter().map(|segment| {
                div()
                    .id(segment.id.key())
                    .look(cn([painted_look(), segment_style_of(segment)]))
            }))
            .children(filled.into_iter().map(|segment| {
                div()
                    .id(segment.id.key())
                    .look(cn([gap_look(), gap_style_of(segment)]))
                    .child(
                        div().look(
                            Look::new()
                                .bg(theme().card)
                                .absolute()
                                .top_0()
                                .bottom_0()
                                .left_0()
                                .w_0p5(),
                        ),
                    )
            }))
            .child(
                div().look(cn([
                    Look::new()
                        .border_color(theme().card)
                        .absolute()
                        .top_0()
                        .bottom_0()
                        .right_0()
                        .border_l_2(),
                    reserve_bar_style,
                ])),
            )
    }
}

struct PartRow {
    key: Key,
    part: ContextPart,
}

component!(PartRow);

impl PartRow {
    #[track_caller]
    pub fn new(part: ContextPart) -> Self {
        Self {
            key: Key::here(),
            part,
        }
    }
}

impl RenderOnce for PartRow {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self { part, .. } = self;

        div()
            .look(
                Look::new()
                    .flex()
                    .h_8()
                    .items_center()
                    .gap_2p5()
                    .px_2()
                    .text_size(px(13.0)),
            )
            .child(PartDot::new().fill(part.id.fill()))
            .child(
                div()
                    .look(Look::new().min_w_0().flex_1().truncate())
                    .child(part.label),
            )
            .child(
                TokenCount::new()
                    .look(Look::new().text_color(theme().muted_foreground))
                    .tokens(part.tokens),
            )
    }
}

struct FileRow {
    key: Key,
    file: ContextItem,
    on_remove: EventHandler<String>,
}

component!(FileRow);

impl FileRow {
    #[track_caller]
    pub fn new(file: ContextItem) -> Self {
        Self {
            key: Key::here(),
            file,
            on_remove: Callback::new(|_| {}),
        }
    }

    pub fn on_remove(mut self, on_remove: impl Fn(String) + 'static) -> Self {
        self.on_remove = Callback::new(on_remove);
        self
    }
}

impl RenderOnce for FileRow {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self {
            file, on_remove, ..
        } = self;

        let remove_label = format!("Remove {} from the context", file.label);
        let file_id = file.id.clone();
        div()
            .look(
                Look::new()
                    .flex()
                    .h_8()
                    .items_center()
                    .gap_2p5()
                    .pl_6()
                    .pr_1()
                    .text_size(px(13.0)),
            )
            .child(
                FileIcon::new().look(
                    Look::new()
                        .text_color(theme().muted_foreground)
                        .size_3p5()
                        .flex_shrink_0(),
                ),
            )
            .child(
                div()
                    .look(
                        Look::new()
                            .min_w_0()
                            .flex_1()
                            .truncate()
                            .font_family(MONO)
                            .text_xs()
                            .line_height(rems(1.0)),
                    )
                    .child(file.label.clone()),
            )
            .child(
                TokenCount::new()
                    .look(Look::new().text_color(theme().muted_foreground))
                    .tokens(file.tokens),
            )
            .child(
                html::button()
                    .look(remove_button_look())
                    .aria_label(remove_label)
                    .on_click(move |_| on_remove.call(file_id.clone()))
                    .child(XIcon::new().look(Look::new().size_3p5())),
            )
    }
}

struct FileItem {
    key: Key,
    file: ContextItem,
    presence: PresenceRow,
    motion: PresenceMotion,
    on_remove: EventHandler<String>,
}

component!(FileItem);

impl FileItem {
    #[track_caller]
    pub fn new(file: ContextItem, presence: PresenceRow, motion: PresenceMotion) -> Self {
        Self {
            key: Key::here(),
            file,
            presence,
            motion,
            on_remove: Callback::new(|_| {}),
        }
    }

    pub fn on_remove(mut self, on_remove: impl Fn(String) + 'static) -> Self {
        self.on_remove = Callback::new(on_remove);
        self
    }
}

impl RenderOnce for FileItem {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            file,
            presence,
            motion,
            on_remove,
            ..
        } = self;

        let presence = use_row_presence(window, cx, presence, motion);
        div()
            .look(cn([Look::new().overflow_hidden(), presence.look()]))
            .child(FileRow::new(file).on_remove(move |event| on_remove.call(event)))
            .carried(presence)
    }
}

struct FilesRow {
    key: Key,
    part: ContextPart,
    on_remove: EventHandler<String>,
}

component!(FilesRow);

impl FilesRow {
    #[track_caller]
    pub fn new(part: ContextPart) -> Self {
        Self {
            key: Key::here(),
            part,
            on_remove: Callback::new(|_| {}),
        }
    }

    pub fn on_remove(mut self, on_remove: impl Fn(String) + 'static) -> Self {
        self.on_remove = Callback::new(on_remove);
        self
    }
}

impl RenderOnce for FilesRow {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            part, on_remove, ..
        } = self;

        let is_open = use_signal(window, cx, || false);
        let panel_id = use_id(window, cx);
        let should_reduce_motion = use_prefers_reduced_motion(window, cx);
        let motion = row_presence_of(should_reduce_motion());
        let list = use_presence_list(window, cx, &part.items, file_key_of, PresenceMode::Sync);
        let has_files = !part.items.is_empty();
        let file_count = part.items.len();
        let open = is_open();
        let own_chevron_look = cn([chevron_look(), chevron_turn_of(open)]);
        div()
            .child(
                html::button()
                    .look(files_toggle_look())
                    .aria_expanded(open)
                    .on_click({
                        let open = open.clone();
                        move |_| is_open.set(!open)
                    })
                    .child(PartDot::new().fill(ContextPartId::Files.fill()))
                    .child(
                        html::sentence()
                            .look(Look::new().min_w_0().flex_1().truncate())
                            .child(part.label)
                            .child(
                                div()
                                    .look(
                                        Look::new()
                                            .text_color(theme().muted_foreground)
                                            .ml_1p5()
                                            .tabular(),
                                    )
                                    .child(file_count.to_string()),
                            ),
                    )
                    .child(
                        TokenCount::new()
                            .look(Look::new().text_color(theme().muted_foreground))
                            .tokens(part.tokens),
                    )
                    .child(ChevronDownIcon::new().look(own_chevron_look)),
            )
            .child(
                Fold::new()
                    .open(open)
                    .id(panel_id.clone())
                    .child(
                        div()
                            .look(Look::new())
                            .role(Role::List)
                            .aria_label("Files in the context")
                            .children(list.rows().into_iter().map(|row| {
                                FileItem::new(row.item, row.presence, motion)
                                    .key(row.key.clone())
                                    .on_remove({
                                        let on_remove = on_remove.clone();
                                        move |event| on_remove.call(event)
                                    })
                            })),
                    )
                    .when(!has_files, |parent| {
                        parent.child(
                            div()
                                .look(
                                    Look::new()
                                        .text_color(theme().muted_foreground)
                                        .pl_6()
                                        .text_xs()
                                        .line_height(rems(2.0)),
                                )
                                .child("No file left in the context"),
                        )
                    }),
            )
    }
}

struct LegendItem {
    key: Key,
    part: ContextPart,
    presence: PresenceRow,
    motion: PresenceMotion,
    on_remove_item: EventHandler<String>,
}

component!(LegendItem);

impl LegendItem {
    #[track_caller]
    pub fn new(part: ContextPart, presence: PresenceRow, motion: PresenceMotion) -> Self {
        Self {
            key: Key::here(),
            part,
            presence,
            motion,
            on_remove_item: Callback::new(|_| {}),
        }
    }

    pub fn on_remove_item(mut self, on_remove_item: impl Fn(String) + 'static) -> Self {
        self.on_remove_item = Callback::new(on_remove_item);
        self
    }
}

impl RenderOnce for LegendItem {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            part,
            presence,
            motion,
            on_remove_item,
            ..
        } = self;

        let presence = use_row_presence(window, cx, presence, motion);
        let is_files = part.id == ContextPartId::Files;
        div()
            .look(cn([Look::new().overflow_hidden(), presence.look()]))
            .map(|parent| {
                if is_files {
                    return parent.child(
                        FilesRow::new(part).on_remove(move |event| on_remove_item.call(event)),
                    );
                }
                parent.child(PartRow::new(part))
            })
            .carried(presence)
    }
}

pub struct ContextWindowBar {
    key: Key,
    budget: ContextBudget,
    on_remove_item: EventHandler<String>,
    on_compact: EventHandler<()>,
    compact_status: CompactStatus,
    can_compact: bool,
    compaction: Option<Compaction>,
    is_compact_pressed: bool,
}

component!(ContextWindowBar);

#[allow(dead_code)]
impl ContextWindowBar {
    #[track_caller]
    pub fn new(budget: ContextBudget, compact_status: CompactStatus) -> Self {
        Self {
            key: Key::here(),
            budget,
            on_remove_item: Callback::new(|_| {}),
            on_compact: Callback::new(|_| {}),
            compact_status,
            can_compact: false,
            compaction: None,
            is_compact_pressed: false,
        }
    }

    pub fn on_remove_item(mut self, on_remove_item: impl Fn(String) + 'static) -> Self {
        self.on_remove_item = Callback::new(on_remove_item);
        self
    }

    pub fn on_compact(mut self, on_compact: impl Fn(()) + 'static) -> Self {
        self.on_compact = Callback::new(on_compact);
        self
    }

    pub fn can_compact(mut self, can_compact: bool) -> Self {
        self.can_compact = can_compact;
        self
    }

    pub fn compaction(mut self, compaction: Compaction) -> Self {
        self.compaction = Some(compaction);
        self
    }

    pub fn is_compact_pressed(mut self, is_compact_pressed: bool) -> Self {
        self.is_compact_pressed = is_compact_pressed;
        self
    }
}

impl RenderOnce for ContextWindowBar {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            budget,
            on_remove_item,
            on_compact,
            compact_status,
            can_compact,
            compaction,
            is_compact_pressed,
            ..
        } = self;

        let should_reduce_motion = use_prefers_reduced_motion(window, cx);
        let motion = row_presence_of(should_reduce_motion());
        let free = free_tokens_of(&budget);
        let title_id = use_id(window, cx);
        let list = use_presence_list(window, cx, &budget.parts, part_key_of, PresenceMode::Sync);
        let reserve_dot = reserve_style();
        div()
            .look(
                Look::new()
                    .bg(theme().card)
                    .ring(theme().hairline, theme().border)
                    .flex()
                    .flex_col()
                    .gap_4()
                    .rounded(theme().radius_xl)
                    .p_4()
                    .shadow_css(&[BoxShadow::new(px(0.0), px(1.0), black().opacity(0.04))
                        .blur_radius(px(2.0))]),
            )
            .child(ContextHeader::new(budget.clone()).title_id(title_id.clone()))
            .child(SegmentBar::new(budget.clone(), compact_status))
            .child(
                div()
                    .look(Look::new().mx_neg_2().flex().flex_col())
                    .role(Role::List)
                    .aria_label("What fills the context")
                    .children(list.rows().into_iter().map(|row| {
                        LegendItem::new(row.item, row.presence, motion)
                            .key(row.key)
                            .on_remove_item({
                                let on_remove_item = on_remove_item.clone();
                                move |event| on_remove_item.call(event)
                            })
                    }))
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .flex()
                                    .h_8()
                                    .items_center()
                                    .gap_2p5()
                                    .px_2()
                                    .text_size(px(13.0)),
                            )
                            .child(
                                div()
                                    .look(
                                        Look::new()
                                            .bg(theme().foreground.opacity(0.08))
                                            .size_2()
                                            .flex_shrink_0()
                                            .rounded_full(),
                                    )
                                    .data("aria-hidden", true),
                            )
                            .child(
                                div()
                                    .look(Look::new().min_w_0().flex_1().truncate())
                                    .child("Free"),
                            )
                            .child(
                                TokenCount::new()
                                    .look(Look::new().text_color(theme().muted_foreground))
                                    .tokens(free),
                            ),
                    )
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .flex()
                                    .h_8()
                                    .items_center()
                                    .gap_2p5()
                                    .px_2()
                                    .text_size(px(13.0)),
                            )
                            .child(
                                div()
                                    .look(cn([
                                        Look::new().size_2().flex_shrink_0().rounded_full(),
                                        reserve_dot,
                                    ]))
                                    .data("aria-hidden", true),
                            )
                            .child(
                                div()
                                    .look(Look::new().min_w_0().flex_1().truncate())
                                    .child("Held for the answer"),
                            )
                            .child(
                                TokenCount::new()
                                    .look(Look::new().text_color(theme().muted_foreground))
                                    .tokens(budget.reserve),
                            ),
                    ),
            )
            .child(
                CompactOffer::new(budget.clone(), compact_status)
                    .can_compact(can_compact)
                    .when_some(compaction, |parent, compaction| {
                        parent.compaction(compaction)
                    })
                    .on_compact(move |event| on_compact.call(event))
                    .is_pressed(is_compact_pressed),
            )
    }
}

pub struct Run05 {
    key: Key,
}

component!(Run05);
ndekoui_gpui::default_new!(Run05);

#[allow(dead_code)]
impl Run05 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for Run05 {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let demo = use_context_session(window, cx, filling_session());
        let session = demo.session;
        let state = demo.state();
        let budget = demo.budget();
        let level = level_of(&budget);
        let announcement = context_announcement_of(level, level.word(), state.compaction);
        let spoken = spoken_unless(session.is_autoplaying(), &announcement).to_string();
        let is_compact_pressed = session.pressed() == Some("compact");
        let kept = use_kept_height(window, cx);
        div()
            .look(cn([
                Look::new().min_h(kept.min_height()),
                Look::new()
                    .flex()
                    .min_h(rems(29.5))
                    .w_full()
                    .max_w(rems(26.0))
                    .flex_col()
                    .gap_2(),
            ]))
            .child(
                ClockGate::new().is_active(session.is_in_view()).child(
                    ContextWindowBar::new(budget, state.compact_status)
                        .on_remove_item({
                            let demo = demo.clone();
                            move |file_id: String| demo.remove_file(file_id)
                        })
                        .on_compact({
                            let demo = demo.clone();
                            move |_: ()| demo.compact()
                        })
                        .can_compact(demo.can_compact())
                        .when_some(state.compaction, |parent, compaction| {
                            parent.compaction(compaction)
                        })
                        .is_compact_pressed(is_compact_pressed),
                ),
            )
            .child(
                div()
                    .look(Look::new().flex().h_7().items_center().justify_end())
                    .child(
                        ReplayButton::new()
                            .is_shown(demo.can_replay())
                            .on_replay(move |_: ()| demo.replay())
                            .label("Replay the conversation"),
                    ),
            )
            .child(LiveRegion::new().message(spoken))
            .child(session.probe())
            .child(kept.probe())
    }
}
