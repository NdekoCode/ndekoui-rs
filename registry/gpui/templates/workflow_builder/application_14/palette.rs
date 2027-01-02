use gpui::{KeyDownEvent, Role};
use ndekoui_gpui::control::prevent_default;
use ndekoui_gpui::drawing::Roots;
use ndekoui_gpui::html;
use ndekoui_gpui::html::WebKey;
use ndekoui_gpui::icons::{PlusIcon, SearchIcon, XIcon};
use ndekoui_gpui::prelude::*;

use crate::components::lib::demonstration::pressed_quiet_of;
use crate::components::ui::brand_tile::BrandTile;
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::components::ui::input::Input;

use super::catalog::{GROUPS, PaletteEntry, PaletteGroup, group_word_of, palette, press_key_of};
use super::data::model_of;
use super::node_tile::{LogicTile, MarkTile, TileSize};
use super::tools::tool_of;

fn row_look() -> Look {
    Look::new()
        .group("entry")
        .relative()
        .flex()
        .h_8()
        .w_full()
        .min_w_0()
        .cursor_pointer()
        .items_center()
        .gap_2()
        .rounded(theme().radius_md)
        .px_1p5()
        .text_left()
        .transition(Moves::COLORS | Moves::MOVE, 150, Curve::OutStrong)
        .hover(|look| look.bg(theme().foreground.opacity(0.05)))
        .focus_visible(|look| look.ring(px(3.0), theme().ring.opacity(0.25)).ring_inset())
        .active(|look| look.scale(0.97))
}

fn clear_look() -> Look {
    Look::new()
        .text_color(theme().muted_foreground)
        .absolute()
        .right_1()
        .top_1_2()
        .flex()
        .size_6()
        .translate_y(relative(-0.5))
        .cursor_pointer()
        .items_center()
        .justify_center()
        .rounded(theme().radius_md)
        .hover(|look| {
            look.bg(theme().foreground.opacity(0.07))
                .text_color(theme().foreground)
        })
        .focus_visible(|look| look.ring(px(3.0), theme().ring.opacity(0.25)))
}

fn plus_look() -> Look {
    Look::new()
        .text_color(theme().muted_foreground)
        .size_3p5()
        .flex_shrink_0()
        .opacity(0.0)
        .transition(Moves::OPACITY, 150, Curve::Default)
        .group_hover("entry", |look| look.opacity(1.0))
        .group_focus_visible("entry", |look| look.opacity(1.0))
}

fn match_start_of(text: &str, query: &str) -> Option<usize> {
    let needle = query.trim().to_lowercase();
    if needle.is_empty() {
        return None;
    }
    let haystack = text.to_lowercase();
    haystack.find(&needle)
}

fn matches(entry: &PaletteEntry, query: &str) -> bool {
    let is_searching = !query.trim().is_empty();
    if !is_searching {
        return true;
    }
    let start = match_start_of(entry.label(), query);
    start.is_some()
}

fn found_of(query: &str) -> Vec<PaletteEntry> {
    let entries = palette().into_iter().filter(|entry| matches(entry, query));
    entries.collect()
}

fn entries_in(found: &[PaletteEntry], group: PaletteGroup) -> Vec<PaletteEntry> {
    let entries = found.iter().filter(|entry| entry.group() == group);
    entries.cloned().collect()
}

fn groups_of(found: &[PaletteEntry]) -> Vec<(PaletteGroup, Vec<PaletteEntry>)> {
    let groups = GROUPS
        .into_iter()
        .map(|group| (group, entries_in(found, group)));
    let filled = groups.filter(|(_, entries)| !entries.is_empty());
    filled.collect()
}

fn match_parts_of(text: &str, query: &str) -> Option<(String, String, String)> {
    let start = match_start_of(text, query)?;
    let needle = query.trim();
    let end = start + needle.len();
    let before = text.get(..start)?;
    let matched = text.get(start..end)?;
    let after = text.get(end..)?;
    Some((before.to_string(), matched.to_string(), after.to_string()))
}

fn matched_text_of(text: &str, query: &str) -> Roots {
    let Some((before, matched, after)) = match_parts_of(text, query) else {
        return Roots::new().child(text.to_string());
    };
    Roots::new()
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
}

fn entry_tile_of(entry: &PaletteEntry) -> AnyElement {
    match entry {
        PaletteEntry::Models { model_id, .. } => {
            let model = model_of(*model_id);
            BrandTile::new().brand(model.brand).into_any_element()
        }
        PaletteEntry::Tools { tool_id, .. } => {
            let tool = tool_of(*tool_id);
            let mark = tool.mark;
            MarkTile::new(mark).size(TileSize::Md).into_any_element()
        }
        PaletteEntry::Logic { logic, .. } => {
            LogicTile::new(*logic).size(TileSize::Md).into_any_element()
        }
    }
}

fn hint_of(entry: &PaletteEntry) -> Option<String> {
    if let PaletteEntry::Logic { hint, .. } = entry {
        return Some(hint.clone());
    }
    None
}

fn is_pressed_key(pressed: Option<&'static str>, key: &str) -> bool {
    pressed == Some(key)
}

struct EntryRow {
    key: Key,
    entry: PaletteEntry,
    query: String,
    pressed: Option<&'static str>,
    on_pick: EventHandler<PaletteEntry>,
}

component!(EntryRow);

impl EntryRow {
    #[track_caller]
    pub fn new(entry: PaletteEntry) -> Self {
        Self {
            key: Key::here(),
            entry,
            query: String::new(),
            pressed: None,
            on_pick: Callback::new(|_| {}),
        }
    }

    pub fn query(mut self, query: impl Into<String>) -> Self {
        self.query = query.into();
        self
    }

    pub fn pressed(mut self, pressed: Option<&'static str>) -> Self {
        self.pressed = pressed;
        self
    }

    pub fn on_pick(mut self, on_pick: impl Fn(PaletteEntry) + 'static) -> Self {
        self.on_pick = Callback::new(on_pick);
        self
    }
}

impl RenderOnce for EntryRow {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self {
            entry,
            query,
            pressed,
            on_pick,
            ..
        } = self;

        let press_key = press_key_of(entry.id());
        let is_pressed = is_pressed_key(pressed, &press_key);
        let hint = hint_of(&entry);
        let tile = entry_tile_of(&entry);
        let matched = matched_text_of(entry.label(), &query);
        let look = cn([row_look(), pressed_quiet_of(is_pressed)]);
        html::button()
            .look(look)
            .on_click(move |_| on_pick.call(entry.clone()))
            .child(tile)
            .child(
                div()
                    .look(
                        Look::new()
                            .flex_shrink_0()
                            .text_size(px(13.0))
                            .font_weight(FontWeight::MEDIUM),
                    )
                    .child(div().look(Look::new().sr_only()).child("Add "))
                    .child(matched),
            )
            .child(
                div()
                    .look(
                        Look::new()
                            .text_color(theme().muted_foreground)
                            .min_w_0()
                            .flex_1()
                            .truncate()
                            .text_xs()
                            .line_height(rems(1.0)),
                    )
                    .when_some(hint, |parent, hint| parent.child(hint)),
            )
            .child(PlusIcon::new().look(plus_look()))
    }
}

struct GroupList {
    key: Key,
    group: PaletteGroup,
    entries: Vec<PaletteEntry>,
    query: String,
    pressed: Option<&'static str>,
    on_pick: EventHandler<PaletteEntry>,
}

component!(GroupList);

impl GroupList {
    #[track_caller]
    pub fn new(group: PaletteGroup, entries: Vec<PaletteEntry>) -> Self {
        Self {
            key: Key::here(),
            group,
            entries,
            query: String::new(),
            pressed: None,
            on_pick: Callback::new(|_| {}),
        }
    }

    pub fn query(mut self, query: impl Into<String>) -> Self {
        self.query = query.into();
        self
    }

    pub fn pressed(mut self, pressed: Option<&'static str>) -> Self {
        self.pressed = pressed;
        self
    }

    pub fn on_pick(mut self, on_pick: impl Fn(PaletteEntry) + 'static) -> Self {
        self.on_pick = Callback::new(on_pick);
        self
    }
}

impl RenderOnce for GroupList {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self {
            group,
            entries,
            query,
            pressed,
            on_pick,
            ..
        } = self;

        let title = group_word_of(group);
        div()
            .look(Look::new().flex().flex_col())
            .child(
                div()
                    .look(
                        Look::new()
                            .text_color(theme().muted_foreground)
                            .flex()
                            .h_6()
                            .items_center()
                            .px_1p5()
                            .text_xs()
                            .line_height(rems(1.0))
                            .font_weight(FontWeight::MEDIUM),
                    )
                    .child(title),
            )
            .child(
                div()
                    .look(Look::new().flex().flex_col())
                    .role(Role::List)
                    .children(entries.into_iter().map(|entry| {
                        div().id(entry.id().to_string()).child(
                            EntryRow::new(entry.clone())
                                .query(query.clone())
                                .pressed(pressed)
                                .on_pick({
                                    let on_pick = on_pick.clone();
                                    move |event| on_pick.call(event)
                                }),
                        )
                    })),
            )
    }
}

pub struct Palette {
    key: Key,
    placement: String,
    pressed: Option<&'static str>,
    on_pick: EventHandler<PaletteEntry>,
    look: Option<Look>,
}

component!(Palette);
ndekoui_gpui::default_new!(Palette);

#[allow(dead_code)]
impl Palette {
    #[track_caller]
    pub fn new() -> Self {
        Self {
            key: Key::here(),
            placement: String::new(),
            pressed: None,
            on_pick: Callback::new(|_| {}),
            look: None,
        }
    }

    pub fn placement(mut self, placement: impl Into<String>) -> Self {
        self.placement = placement.into();
        self
    }

    pub fn pressed(mut self, pressed: Option<&'static str>) -> Self {
        self.pressed = pressed;
        self
    }

    pub fn on_pick(mut self, on_pick: impl Fn(PaletteEntry) + 'static) -> Self {
        self.on_pick = Callback::new(on_pick);
        self
    }

    pub fn look(mut self, look: Look) -> Self {
        self.look = Some(look);
        self
    }
}

impl RenderOnce for Palette {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            placement,
            pressed,
            on_pick,
            look,
            ..
        } = self;

        let query = use_signal(window, cx, String::new);
        let typed = query();
        let found = found_of(&typed);
        let has_query = !typed.is_empty();
        let has_nothing = found.is_empty();
        let first = found.first().cloned();
        let groups = groups_of(&found);
        let pick_first_from_keys = {
            let has_query = has_query.clone();
            let on_pick = on_pick.clone();
            move |event: KeyDownEvent| {
                let is_enter = html::key_of(&event) == WebKey::Enter;
                let is_pick = is_enter && has_query;
                if !is_pick {
                    return;
                }
                let Some(first) = first.clone() else {
                    return;
                };
                prevent_default();
                on_pick.call(first);
            }
        };
        let caller = look.unwrap_or_default();
        let looks = cn([
            Look::new().flex().min_h_0().w_full().flex_col().gap_2(),
            caller,
        ]);
        let shown_query = typed.trim();
        let no_match_line = format!("No step matches \"{shown_query}\"");
        div()
            .look(looks)
            .child(
                div()
                    .look(Look::new().flex().flex_col().px_1p5())
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .text_size(px(13.0))
                                    .font_weight(FontWeight::SEMIBOLD),
                            )
                            .child("Add a step"),
                    )
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .text_color(theme().muted_foreground)
                                    .truncate()
                                    .text_xs()
                                    .line_height(rems(1.0)),
                            )
                            .child(placement),
                    ),
            )
            .child(
                div()
                    .look(Look::new().relative().flex_shrink_0())
                    .child(
                        SearchIcon::new().look(
                            Look::new()
                                .text_color(theme().muted_foreground)
                                .pointer_events_none()
                                .absolute()
                                .left_2()
                                .top_1_2()
                                .size_3p5()
                                .translate_y(relative(-0.5)),
                        ),
                    )
                    .child(
                        Input::new()
                            .look(Look::new().pl_7().pr_8())
                            .r#type("search")
                            .value(typed.clone())
                            .aria_label("Search the steps")
                            .placeholder("Search steps")
                            .on_value_change({
                                let query = query.clone();
                                move |value: String| query.set(value)
                            })
                            .on_key_down(pick_first_from_keys),
                    )
                    .when(has_query, |parent| {
                        parent.child(
                            html::button()
                                .look(clear_look())
                                .aria_label("Clear the search")
                                .on_click({
                                    let query = query.clone();
                                    move |_| query.set(String::new())
                                })
                                .child(XIcon::new().look(Look::new().size_3p5())),
                        )
                    }),
            )
            .child(
                div()
                    .look(
                        Look::new()
                            .relative()
                            .mx_neg_1()
                            .flex()
                            .min_h_0()
                            .flex_1()
                            .flex_col()
                            .gap_2()
                            .overflow_y_scroll()
                            .px_1()
                            .pb_1(),
                    )
                    .children(groups.into_iter().map(|(group, entries)| {
                        GroupList::new(group, entries)
                            .key(group_word_of(group))
                            .query(typed.clone())
                            .pressed(pressed)
                            .on_pick({
                                let on_pick = on_pick.clone();
                                move |event| on_pick.call(event)
                            })
                    }))
                    .when(has_nothing, |parent| {
                        parent.child(
                            div()
                                .look(
                                    Look::new()
                                        .flex()
                                        .flex_col()
                                        .items_start()
                                        .gap_2()
                                        .px_1p5()
                                        .py_2(),
                                )
                                .child(
                                    div()
                                        .look(
                                            Look::new()
                                                .text_color(theme().muted_foreground)
                                                .text_size(px(13.0)),
                                        )
                                        .child(no_match_line),
                                )
                                .child(
                                    Button::new()
                                        .r#type("button")
                                        .variant(ButtonVariant::Outline)
                                        .size(ButtonSize::Sm)
                                        .on_click(move |_| query.set(String::new()))
                                        .child("Clear the search"),
                                ),
                        )
                    }),
            )
    }
}
