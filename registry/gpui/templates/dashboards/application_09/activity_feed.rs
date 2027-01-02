use gpui::Role;
use ndekoui_gpui::drawing::Drawing;
use ndekoui_gpui::icons::{CircleXIcon, LoaderIcon};
use ndekoui_gpui::motion::{
    PresenceMode, PresenceMotion, PresenceRow, use_presence_list, use_row_presence,
};
use ndekoui_gpui::prelude::*;

use crate::components::lib::agent_run::series_color_of;
use crate::components::lib::motion_presets::{fade_presence, row_presence_of};
use crate::components::ui::avatar::Avatar;
use crate::components::ui::chat_motion::Swap;
use crate::components::ui::drawn_check::{DrawnCheck, DrawnCheckEntrance, DrawnCheckTone};
use crate::components::ui::mesh_tile::{MeshTile, MeshTileSize};

use super::activity_view::{EntryMark, EntryView, view_of_entry};
use super::data::{AgentId, CURRENT_PERSON, agent_of};
use super::session::{ActivityEntry, EntryKey};

const SHOWN_ENTRIES: usize = 6;

fn shown_of(activity: &[ActivityEntry]) -> Vec<ActivityEntry> {
    let shown = activity.iter().take(SHOWN_ENTRIES);
    shown.copied().collect()
}

fn key_of_entry(entry: &ActivityEntry) -> EntryKey {
    entry.key()
}

fn key_text_of(key: EntryKey) -> String {
    match key {
        EntryKey::Run(id) => format!("run-{}", id.value()),
        EntryKey::Decision(id) => format!("decision-{}", id.value()),
    }
}

fn text_of(lines: &EntryView) -> String {
    lines.text.clone()
}

fn mark_glyph_of(mark: EntryMark, starts_at_rest: bool) -> AnyElement {
    if mark == EntryMark::Running {
        return LoaderIcon::new()
            .look(
                Look::new()
                    .text_color(theme().muted_foreground)
                    .size_4()
                    .animate(Animation::Spin),
            )
            .into_any_element();
    }
    if mark == EntryMark::Denied {
        return CircleXIcon::new()
            .look(Look::new().text_color(theme().muted_foreground).size_4())
            .into_any_element();
    }
    DrawnCheck::new()
        .tone(DrawnCheckTone::Success)
        .entrance(DrawnCheckEntrance::Draw)
        .starts_at_rest(starts_at_rest)
        .into_any_element()
}

fn who_of(agent_id: Option<AgentId>) -> AnyElement {
    let Some(agent_id) = agent_id else {
        return Avatar::new()
            .look(Look::new().size_7())
            .seed(CURRENT_PERSON.name)
            .into_any_element();
    };
    let agent = agent_of(agent_id);
    let color = series_color_of(agent.series);
    MeshTile::new()
        .seed(agent.name)
        .color(color)
        .size(MeshTileSize::Lg)
        .into_any_element()
}

struct EntryLines {
    key: Key,
    lines: EntryView,
    presence: PresenceRow,
}

component!(EntryLines);

impl EntryLines {
    #[track_caller]
    pub fn new(lines: EntryView, presence: PresenceRow) -> Self {
        Self {
            key: Key::here(),
            lines,
            presence,
        }
    }
}

impl RenderOnce for EntryLines {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            lines, presence, ..
        } = self;

        let presence = use_row_presence(window, cx, presence, fade_presence());
        div()
            .look(presence.look())
            .child(
                div()
                    .look(Look::new().text_size(px(13.0)).line_height(rems(1.25)))
                    .child(lines.text.clone()),
            )
            .child(
                div()
                    .look(
                        Look::new()
                            .text_color(theme().muted_foreground)
                            .text_xs()
                            .line_height(rems(1.0)),
                    )
                    .child(lines.detail.clone()),
            )
            .carried(presence)
    }
}

struct ActivityRow {
    key: Key,
    entry: ActivityEntry,
}

component!(ActivityRow);

impl ActivityRow {
    #[track_caller]
    pub fn new(entry: ActivityEntry) -> Self {
        Self {
            key: Key::here(),
            entry,
        }
    }
}

impl RenderOnce for ActivityRow {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self { entry, .. } = self;

        let entry_view = view_of_entry(&entry);
        let mark = entry_view.mark;
        let who = who_of(entry_view.agent_id);
        let lines = [entry_view];
        let line_list = use_presence_list(window, cx, &lines, text_of, PresenceMode::PopLayout);
        let line_rows = line_list.rows();
        let has_rendered = use_hook(window, cx, || CopyValue::new(false));
        use_effect(window, cx, {
            let has_rendered = has_rendered.clone();
            move || has_rendered.set(true)
        });
        let starts_at_rest = !has_rendered.cloned();
        let mark_glyph = Drawing::new({
            let mark = mark.clone();
            move || mark_glyph_of(mark, starts_at_rest)
        });
        div()
            .look(Look::new().flex().items_start().gap_3().px_4().py_2p5())
            .child(who)
            .child(
                div()
                    .look(Look::new().relative().min_w_0().flex_1())
                    .children(
                        line_rows.into_iter().map(|row| {
                            EntryLines::new(row.item, row.presence).key(row.key.clone())
                        }),
                    ),
            )
            .child(
                div()
                    .look(
                        Look::new()
                            .mt_0p5()
                            .flex()
                            .size(px(18.0))
                            .flex_shrink_0()
                            .items_center()
                            .justify_center(),
                    )
                    .child(
                        Swap::new()
                            .swap_key(mark.value())
                            .content(move || mark_glyph.clone()),
                    ),
            )
    }
}

struct ActivityItem {
    key: Key,
    entry: ActivityEntry,
    presence: PresenceRow,
    motion: PresenceMotion,
}

component!(ActivityItem);

impl ActivityItem {
    #[track_caller]
    pub fn new(entry: ActivityEntry, presence: PresenceRow, motion: PresenceMotion) -> Self {
        Self {
            key: Key::here(),
            entry,
            presence,
            motion,
        }
    }
}

impl RenderOnce for ActivityItem {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            entry,
            presence,
            motion,
            ..
        } = self;

        let presence = use_row_presence(window, cx, presence, motion);
        div()
            .look(cn([Look::new().overflow_hidden(), presence.look()]))
            .child(ActivityRow::new(entry))
            .carried(presence)
    }
}

pub struct ActivityFeed {
    key: Key,
    activity: Vec<ActivityEntry>,
}

component!(ActivityFeed);

#[allow(dead_code)]
impl ActivityFeed {
    #[track_caller]
    pub fn new(activity: Vec<ActivityEntry>) -> Self {
        Self {
            key: Key::here(),
            activity,
        }
    }
}

impl RenderOnce for ActivityFeed {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self { activity, .. } = self;

        let should_reduce_motion = use_prefers_reduced_motion(window, cx);
        let row_motion = row_presence_of(should_reduce_motion());
        let shown = shown_of(&activity);
        let list = use_presence_list(window, cx, &shown, key_of_entry, PresenceMode::Sync);
        let rows = list.rows();
        div()
            .look(
                Look::new()
                    .bg(theme().card)
                    .ring(theme().hairline, theme().border)
                    .flex()
                    .flex_col()
                    .rounded(theme().radius_xl)
                    .pt_4()
                    .pb_1p5()
                    .shadow_css(&[BoxShadow::new(px(0.0), px(1.0), black().opacity(0.04))
                        .blur_radius(px(2.0))])
                    .dark(|look| look.bg(theme().foreground.opacity(0.03))),
            )
            .child(
                div()
                    .look(
                        Look::new()
                            .px_4()
                            .pb_2()
                            .text_sm()
                            .line_height(rems(1.25))
                            .font_weight(FontWeight::MEDIUM),
                    )
                    .child("Recent activity"),
            )
            .child(
                div()
                    .look(Look::new().flex().flex_col())
                    .role(Role::List)
                    .children(rows.into_iter().map(|row| {
                        ActivityItem::new(row.item, row.presence, row_motion)
                            .key(key_text_of(row.key))
                    })),
            )
    }
}
