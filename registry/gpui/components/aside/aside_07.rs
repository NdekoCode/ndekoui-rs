use gpui::{ClickEvent, Role};
use ndekoui_gpui::html;
use ndekoui_gpui::icons::{SearchIcon, XIcon};
use ndekoui_gpui::motion::{
    PresenceMode, PresenceMotion, PresenceRow, use_presence, use_presence_list, use_row_presence,
};
use ndekoui_gpui::prelude::*;

use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::components::ui::input::Input;
use crate::components::ui::kbd::{Kbd, KbdGroup};

use super::parts::aside_frame::{AsideCloseButton, AsideDescription, AsidePreview, AsideTitle};
use super::parts::motion::row_variants_of;

struct Shortcut {
    label: &'static str,
    strokes: &'static [&'static [&'static str]],
}

struct ShortcutGroup {
    title: &'static str,
    shortcuts: &'static [Shortcut],
}

static GROUPS: [ShortcutGroup; 3] = [
    ShortcutGroup {
        title: "General",
        shortcuts: &[
            Shortcut {
                label: "Open the command menu",
                strokes: &[&["⌘", "K"]],
            },
            Shortcut {
                label: "Search tasks",
                strokes: &[&["/"]],
            },
            Shortcut {
                label: "Show keyboard shortcuts",
                strokes: &[&["?"]],
            },
        ],
    },
    ShortcutGroup {
        title: "Navigation",
        shortcuts: &[
            Shortcut {
                label: "Go to the inbox",
                strokes: &[&["G"], &["I"]],
            },
            Shortcut {
                label: "Go to my tasks",
                strokes: &[&["G"], &["T"]],
            },
            Shortcut {
                label: "Go to timesheets",
                strokes: &[&["G"], &["S"]],
            },
            Shortcut {
                label: "Next task",
                strokes: &[&["J"]],
            },
            Shortcut {
                label: "Previous task",
                strokes: &[&["K"]],
            },
        ],
    },
    ShortcutGroup {
        title: "Tasks",
        shortcuts: &[
            Shortcut {
                label: "Create a task",
                strokes: &[&["C"]],
            },
            Shortcut {
                label: "Assign to me",
                strokes: &[&["I"]],
            },
            Shortcut {
                label: "Change the status",
                strokes: &[&["S"]],
            },
            Shortcut {
                label: "Set the priority",
                strokes: &[&["P"]],
            },
            Shortcut {
                label: "Start or stop the timer",
                strokes: &[&["T"]],
            },
            Shortcut {
                label: "Copy the task link",
                strokes: &[&["⌘", "⇧", "C"]],
            },
        ],
    },
];

fn search_icon_look() -> Look {
    Look::new()
        .text_color(theme().muted_foreground)
        .pointer_events_none()
        .absolute()
        .top_1_2()
        .left_2p5()
        .size_4()
        .translate_y(relative(-0.5))
}

fn normalized(text: &str) -> String {
    let trimmed = text.trim();
    trimmed.to_lowercase()
}

fn matches_query(shortcut: &Shortcut, query: &str) -> bool {
    if query.is_empty() {
        return true;
    }
    let label = shortcut.label.to_lowercase();
    label.contains(query)
}

fn match_count_label(count: usize) -> String {
    if count == 1 {
        return "1 shortcut".to_string();
    }
    format!("{count} shortcuts")
}

fn matching_shortcuts_of(group: &ShortcutGroup, query: &str) -> Vec<usize> {
    let shortcuts = group.shortcuts.iter().enumerate();
    let matching = shortcuts.filter(|(_, shortcut)| matches_query(shortcut, query));
    matching.map(|(index, _)| index).collect()
}

fn visible_groups_of(query: &str) -> Vec<usize> {
    let groups = GROUPS.iter().enumerate();
    let visible = groups.filter(|(_, group)| !matching_shortcuts_of(group, query).is_empty());
    visible.map(|(index, _)| index).collect()
}

fn match_count_of(query: &str) -> usize {
    let counts = GROUPS
        .iter()
        .map(|group| matching_shortcuts_of(group, query).len());
    counts.sum()
}

fn match_parts_of(
    label: &'static str,
    query: &str,
) -> Option<(&'static str, &'static str, &'static str)> {
    if query.is_empty() {
        return None;
    }
    let lower_label = label.to_lowercase();
    let start = lower_label.find(query)?;
    let end = start + query.len();
    let before = label.get(..start)?;
    let matched = label.get(start..end)?;
    let after = label.get(end..)?;
    Some((before, matched, after))
}

struct HighlightedLabel {
    key: Key,
    label: &'static str,
    query: String,
}

component!(HighlightedLabel);

impl HighlightedLabel {
    #[track_caller]
    pub fn new() -> Self {
        Self {
            key: Key::here(),
            label: "",
            query: String::new(),
        }
    }

    pub fn label(mut self, label: &'static str) -> Self {
        self.label = label;
        self
    }

    pub fn query(mut self, query: impl Into<String>) -> Self {
        self.query = query.into();
        self
    }
}

impl RenderOnce for HighlightedLabel {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self { label, query, .. } = self;

        let parts = match_parts_of(label, &query);
        let Some((before, matched, after)) = parts else {
            return div().child(label).into_any_element();
        };
        html::inline()
            .child(before)
            .child(
                div()
                    .look(
                        Look::new()
                            .bg(theme().primary.opacity(0.15))
                            .text_color(theme().foreground)
                            .rounded(px(3.0)),
                    )
                    .child(matched),
            )
            .child(after)
            .into_any_element()
    }
}

struct Strokes {
    key: Key,
    strokes: &'static [&'static [&'static str]],
}

component!(Strokes);

impl Strokes {
    #[track_caller]
    pub fn new(strokes: &'static [&'static [&'static str]]) -> Self {
        Self {
            key: Key::here(),
            strokes,
        }
    }
}

impl RenderOnce for Strokes {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self { strokes, .. } = self;

        div()
            .look(Look::new().flex().flex_shrink_0().items_center().gap_1p5())
            .children(strokes.iter().enumerate().map(|(index, keys)| {
                div()
                    .id(index)
                    .look(Look::new().flex().items_center().gap_1p5())
                    .when(index > 0, |parent| {
                        parent.child(
                            div()
                                .look(
                                    Look::new()
                                        .text_color(theme().muted_foreground)
                                        .text_size(px(11.0)),
                                )
                                .child("then"),
                        )
                    })
                    .child(
                        KbdGroup::new()
                            .children(keys.iter().map(|key| Kbd::new().key(*key).child(*key))),
                    )
            }))
    }
}

struct ShortcutRow {
    key: Key,
    group_index: usize,
    shortcut_index: usize,
    presence: PresenceRow,
    motion: PresenceMotion,
    query: String,
}

component!(ShortcutRow);

impl ShortcutRow {
    #[track_caller]
    pub fn new(presence: PresenceRow, motion: PresenceMotion) -> Self {
        Self {
            key: Key::here(),
            group_index: 0,
            shortcut_index: 0,
            presence,
            motion,
            query: String::new(),
        }
    }

    pub fn group_index(mut self, group_index: usize) -> Self {
        self.group_index = group_index;
        self
    }

    pub fn shortcut_index(mut self, shortcut_index: usize) -> Self {
        self.shortcut_index = shortcut_index;
        self
    }

    pub fn query(mut self, query: impl Into<String>) -> Self {
        self.query = query.into();
        self
    }
}

impl RenderOnce for ShortcutRow {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            group_index,
            shortcut_index,
            presence,
            motion,
            query,
            ..
        } = self;

        let presence = use_row_presence(window, cx, presence, motion);
        let shortcut = &GROUPS[group_index].shortcuts[shortcut_index];
        div()
            .look(presence.look())
            .child(
                div()
                    .look(
                        Look::new()
                            .flex()
                            .min_h_9()
                            .items_center()
                            .gap_3()
                            .text_size(px(13.0)),
                    )
                    .child(
                        div()
                            .look(Look::new().min_w_0().flex_1())
                            .child(HighlightedLabel::new().label(shortcut.label).query(query)),
                    )
                    .child(Strokes::new(shortcut.strokes)),
            )
            .carried(presence)
    }
}

struct GroupSection {
    key: Key,
    group_index: usize,
    presence: PresenceRow,
    motion: PresenceMotion,
    query: String,
}

component!(GroupSection);

impl GroupSection {
    #[track_caller]
    pub fn new(presence: PresenceRow, motion: PresenceMotion) -> Self {
        Self {
            key: Key::here(),
            group_index: 0,
            presence,
            motion,
            query: String::new(),
        }
    }

    pub fn group_index(mut self, group_index: usize) -> Self {
        self.group_index = group_index;
        self
    }

    pub fn query(mut self, query: impl Into<String>) -> Self {
        self.query = query.into();
        self
    }
}

impl RenderOnce for GroupSection {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            group_index,
            presence,
            motion,
            query,
            ..
        } = self;

        let presence = use_row_presence(window, cx, presence, motion);
        let group = &GROUPS[group_index];
        let matching = matching_shortcuts_of(group, &query);
        let rows = use_presence_list(
            window,
            cx,
            &matching,
            |index: &usize| *index,
            PresenceMode::Sync,
        );
        let shortcut_rows = rows.rows();
        div()
            .look(presence.look())
            .role(Role::Region)
            .aria_label(group.title)
            .child(
                div()
                    .look(
                        Look::new()
                            .text_color(theme().muted_foreground)
                            .pt_3()
                            .pb_1()
                            .text_xs()
                            .line_height(rems(1.0))
                            .font_weight(FontWeight::MEDIUM),
                    )
                    .child(group.title),
            )
            .child(
                div()
                    .look(Look::new().flex().flex_col())
                    .role(Role::List)
                    .children(shortcut_rows.into_iter().map(|row| {
                        ShortcutRow::new(row.presence, motion)
                            .key(row.key)
                            .group_index(group_index)
                            .shortcut_index(row.item)
                            .query(query.clone())
                    })),
            )
            .carried(presence)
    }
}

struct KeyboardShortcuts {
    key: Key,
}

component!(KeyboardShortcuts);

impl KeyboardShortcuts {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for KeyboardShortcuts {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let query = use_signal(window, cx, String::new);
        let search_id = use_id(window, cx);
        let should_reduce_motion = use_prefers_reduced_motion(window, cx);
        let row_variants = row_variants_of(should_reduce_motion());
        let typed = query();
        let normalized_query = normalized(&typed);
        let match_count = match_count_of(&normalized_query);
        let has_matches = match_count > 0;
        let empty_presence = use_presence(window, cx, !has_matches, row_variants);
        let visible_groups = visible_groups_of(&normalized_query);
        let rows = use_presence_list(
            window,
            cx,
            &visible_groups,
            |index: &usize| *index,
            PresenceMode::Sync,
        );
        let group_rows = rows.rows();
        let count_label = match_count_label(match_count);
        let trimmed = typed.trim();
        let empty_message = format!("No shortcut matches “{trimmed}”");
        let change_query = {
            let query = query.clone();
            move |next: String| query.set(next)
        };
        let clear_query = move |_: ClickEvent| query.set(String::new());
        div()
            .look(Look::new().flex().flex_col().gap_5().p_5())
            .child(
                div()
                    .look(Look::new().flex().items_start().gap_3())
                    .child(
                        div()
                            .look(Look::new().flex().min_w_0().flex_1().flex_col().gap_1())
                            .child(AsideTitle::new().child("Keyboard shortcuts"))
                            .child(AsideDescription::new().child(count_label)),
                    )
                    .child(
                        AsideCloseButton::new()
                            .look(Look::new().mt_neg_1().mr_neg_2())
                            .label("Close shortcuts"),
                    ),
            )
            .child(
                div()
                    .look(Look::new().relative())
                    .child(
                        html::label()
                            .look(Look::new().sr_only())
                            .r#for(search_id.clone())
                            .child("Filter shortcuts"),
                    )
                    .child(SearchIcon::new().look(search_icon_look()))
                    .child(
                        Input::new()
                            .look(Look::new().pl_8())
                            .id(search_id)
                            .r#type("search")
                            .value(typed)
                            .placeholder("Filter by action")
                            .on_value_change(change_query),
                    ),
            )
            .child(
                div()
                    .look(Look::new().mt_neg_3().flex().flex_col())
                    .when(empty_presence.is_mounted(), |parent| {
                        parent.child(
                            div()
                                .look(empty_presence.look())
                                .child(
                                    div()
                                        .look(
                                            Look::new()
                                                .flex()
                                                .flex_col()
                                                .items_start()
                                                .gap_2()
                                                .pt_3(),
                                        )
                                        .child(
                                            div()
                                                .look(Look::new().text_size(px(13.0)))
                                                .child(empty_message),
                                        )
                                        .child(
                                            Button::new()
                                                .variant(ButtonVariant::Outline)
                                                .size(ButtonSize::Sm)
                                                .on_click(clear_query)
                                                .child(XIcon::new())
                                                .child("Clear filter"),
                                        ),
                                )
                                .carried(empty_presence),
                        )
                    })
                    .children(group_rows.into_iter().map(|row| {
                        GroupSection::new(row.presence, row_variants)
                            .key(row.key)
                            .group_index(row.item)
                            .query(normalized_query.clone())
                    })),
            )
    }
}

fn keyboard_shortcuts(_: ()) -> AnyElement {
    KeyboardShortcuts::new().into_any_element()
}

pub struct Aside07 {
    key: Key,
}

component!(Aside07);
ndekoui_gpui::default_new!(Aside07);

#[allow(dead_code)]
impl Aside07 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for Aside07 {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        AsidePreview::new(keyboard_shortcuts).trigger_label("Open keyboard shortcuts")
    }
}
