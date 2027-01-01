use gpui::{ClickEvent, Role};
use ndekoui_gpui::html;
use ndekoui_gpui::icons::{ChevronRightIcon, XIcon};
use ndekoui_gpui::prelude::*;

use crate::components::lib::words::count_of;
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::components::ui::checkbox::Checkbox;

use super::parts::looks::column_look;
use super::parts::places::{
    Path, child_of, columns_of, is_leaf, key_of, leaves_under, place_at, places_at, text_of,
};

const SHOWN_TAGS: usize = 3;

fn tag_look() -> Look {
    Look::new()
        .bg(theme().foreground.opacity(0.06))
        .flex()
        .h_6()
        .max_w_full()
        .items_center()
        .gap_1()
        .rounded_full()
        .pr_1()
        .pl_2p5()
        .text_xs()
        .line_height(rems(1.0))
        .transition(Moves::OPACITY | Moves::MOVE, 200, Curve::OutStrong)
        .motion_reduce(|look| look.transition_moves(Moves::OPACITY))
        .starting(|look| look.scale(0.9).opacity(0.0))
}

fn drop_look() -> Look {
    Look::new()
        .text_color(theme().muted_foreground)
        .flex()
        .size_4()
        .cursor_pointer()
        .items_center()
        .justify_center()
        .rounded_full()
        .hover(|look| {
            look.bg(theme().foreground.opacity(0.1))
                .text_color(theme().foreground)
        })
        .focus_visible(|look| look.ring(px(3.0), theme().ring.opacity(0.4)))
        .svg_look(|look| look.size_3())
}

fn open_look() -> Look {
    Look::new()
        .flex()
        .h_8()
        .min_w_0()
        .flex_1()
        .cursor_pointer()
        .items_center()
        .gap_2()
        .rounded(theme().radius_md)
        .px_1p5()
        .text_left()
        .text_size(px(13.0))
        .hover(|look| look.bg(theme().foreground.opacity(0.05)))
        .focus_visible(|look| look.ring(px(3.0), theme().ring.opacity(0.4)))
        .when_data("aria-expanded", |look| {
            look.bg(theme().foreground.opacity(0.07))
        })
        .svg_look(|look| look.size_3p5())
}

#[derive(Clone, Copy, Debug, PartialEq)]
enum Tick {
    None,
    Some,
    All,
}

#[derive(Clone, Debug, PartialEq)]
struct Zones {
    chosen: Vec<Path>,
    column: Path,
}

impl Zones {
    fn new() -> Self {
        Self {
            chosen: leaves_under(&[0, 0]),
            column: vec![0],
        }
    }

    fn tick_of(&self, path: &[usize]) -> Tick {
        let leaves = leaves_under(path);
        let chosen = leaves.iter().filter(|leaf| self.chosen.contains(leaf));
        let count = chosen.count();
        if count == 0 {
            return Tick::None;
        }
        if count == leaves.len() {
            return Tick::All;
        }
        Tick::Some
    }

    fn toggle(&mut self, path: &[usize]) {
        let leaves = leaves_under(path);
        let was_full = self.tick_of(path) == Tick::All;
        self.chosen.retain(|kept| !leaves.contains(kept));
        if !was_full {
            self.chosen.extend(leaves);
        }
    }

    fn tags_under(&self, path: &[usize]) -> Vec<Path> {
        let is_full = !path.is_empty() && self.tick_of(path) == Tick::All;
        if is_full {
            return vec![path.to_vec()];
        }
        let mut tags = Vec::new();
        for index in 0..places_at(path).len() {
            tags.extend(self.tags_under(&child_of(path, index)));
        }
        tags
    }

    fn tags(&self) -> Vec<Path> {
        let mut tags = self.tags_under(&[]);
        tags.truncate(SHOWN_TAGS);
        tags
    }

    fn hidden_count(&self) -> usize {
        self.tags_under(&[]).len().saturating_sub(SHOWN_TAGS)
    }

    fn summary(&self) -> String {
        match self.chosen.len() {
            0 => "No place yet, the offer would reach nobody".to_string(),
            count => format!("The offer reaches {}", count_of(count, "place", None)),
        }
    }
}

fn children_of(parent: &[usize]) -> Vec<Path> {
    let indexes = 0..places_at(parent).len();
    indexes.map(|index| child_of(parent, index)).collect()
}

fn name_at(path: &[usize]) -> &'static str {
    place_at(path).map(|place| place.name).unwrap_or_default()
}

struct ZoneRow {
    key: Key,
    path: Path,
    zones: Signal<Zones>,
}

component!(ZoneRow);

impl ZoneRow {
    #[track_caller]
    pub fn new(path: Path, zones: Signal<Zones>) -> Self {
        Self {
            key: Key::here(),
            path,
            zones,
        }
    }
}

impl RenderOnce for ZoneRow {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self { path, zones, .. } = self;

        let name = name_at(&path);
        let is_final = is_leaf(&path);
        let path = use_signal(window, cx, || path);
        let toggle = {
            let path = path.clone();
            let zones = zones.clone();
            move |_: bool| {
                let path = path.peek().clone();
                zones.write().toggle(&path);
            }
        };
        let open = {
            let path = path.clone();
            let zones = zones.clone();
            move |_: ClickEvent| {
                let path = path.peek().clone();
                if is_leaf(&path) {
                    zones.write().toggle(&path);
                    return;
                }
                zones.write().column = path;
            }
        };
        div()
            .look(
                Look::new()
                    .flex()
                    .h_8()
                    .flex_shrink_0()
                    .items_center()
                    .gap_1p5()
                    .pl_2(),
            )
            .child(
                Checkbox::new()
                    .aria_label(format!("Choose {name}"))
                    .checked(zones.read().tick_of(&path.read()) == Tick::All)
                    .indeterminate(zones.read().tick_of(&path.read()) == Tick::Some)
                    .on_checked_change(toggle),
            )
            .child(
                html::button()
                    .look(open_look())
                    .aria_expanded(zones.read().column.starts_with(&path.read()))
                    .on_click(open)
                    .child(
                        div()
                            .look(Look::new().min_w_0().flex_1().truncate())
                            .child(name),
                    )
                    .when(!is_final, |parent| {
                        parent.child(
                            ChevronRightIcon::new()
                                .look(Look::new().text_color(theme().muted_foreground)),
                        )
                    }),
            )
    }
}

struct ZoneTag {
    key: Key,
    path: Path,
    zones: Signal<Zones>,
}

component!(ZoneTag);

impl ZoneTag {
    #[track_caller]
    pub fn new(path: Path, zones: Signal<Zones>) -> Self {
        Self {
            key: Key::here(),
            path,
            zones,
        }
    }
}

impl RenderOnce for ZoneTag {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self { path, zones, .. } = self;

        let name = name_at(&path);
        let path = use_signal(window, cx, || path);
        let remove = move |_: ClickEvent| {
            let path = path.peek().clone();
            zones.write().toggle(&path);
        };
        div()
            .look(tag_look())
            .child(div().look(Look::new().truncate()).child(name))
            .child(
                html::button()
                    .look(drop_look())
                    .aria_label(format!("Remove {name}"))
                    .on_click(remove)
                    .child(XIcon::new()),
            )
    }
}

pub struct Cascader03 {
    key: Key,
}

component!(Cascader03);
ndekoui_gpui::default_new!(Cascader03);

#[allow(dead_code)]
impl Cascader03 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for Cascader03 {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let zones = use_signal(window, cx, Zones::new);
        div()
            .look(
                Look::new()
                    .bg(theme().card)
                    .ring(theme().hairline, theme().border)
                    .flex()
                    .w_full()
                    .min_w_0()
                    .max_w(rems(36.0))
                    .flex_col()
                    .overflow_hidden()
                    .rounded(theme().radius_xl)
                    .shadow_css(&[BoxShadow::new(px(0.0), px(1.0), black().opacity(0.04))
                        .blur_radius(px(2.0))]),
            )
            .role(Role::Region)
            .aria_label("Where the offer shows")
            .child(
                div()
                    .look(
                        Look::new()
                            .hairline_b()
                            .border_color(theme().border)
                            .flex()
                            .flex_col()
                            .gap_2()
                            .p_4(),
                    )
                    .child(
                        div()
                            .look(Look::new().flex().items_center().justify_between().gap_2())
                            .child(
                                div()
                                    .look(
                                        Look::new()
                                            .text_sm()
                                            .line_height(rems(1.25))
                                            .font_weight(FontWeight::MEDIUM),
                                    )
                                    .child("Where the offer shows"),
                            )
                            .child(
                                Button::new()
                                    .variant(ButtonVariant::Ghost)
                                    .size(ButtonSize::Sm)
                                    .disabled(zones.read().chosen.is_empty())
                                    .on_click({
                                        let zones = zones.clone();
                                        move |_| zones.write().chosen.clear()
                                    })
                                    .child("Clear"),
                            ),
                    )
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .flex()
                                    .min_h_6()
                                    .flex_wrap()
                                    .items_center()
                                    .gap_1p5(),
                            )
                            .role(Role::List)
                            .aria_label("Chosen places")
                            .children(
                                zones.read().tags().into_iter().map(|path| {
                                    ZoneTag::new(path.clone(), zones).key(key_of(&path))
                                }),
                            )
                            .when(zones.read().hidden_count() > 0, |parent| {
                                parent.child(
                                    div()
                                        .look(
                                            Look::new()
                                                .text_color(theme().muted_foreground)
                                                .text_xs()
                                                .line_height(rems(1.0))
                                                .tabular(),
                                        )
                                        .child(format!("and {} more", zones.read().hidden_count())),
                                )
                            })
                            .when(zones.read().chosen.is_empty(), |parent| {
                                parent.child(
                                    div()
                                        .look(
                                            Look::new()
                                                .text_color(theme().muted_foreground)
                                                .text_xs()
                                                .line_height(rems(1.0)),
                                        )
                                        .child("Tick a region, a town or a single shop"),
                                )
                            }),
                    ),
            )
            .child(
                div()
                    .look(Look::new().flex().h(rems(15.0)).overflow_x_scroll())
                    .children(columns_of(&zones.read().column).into_iter().map(|parent| {
                        div()
                            .id(key_of(&parent))
                            .look(cn([column_look(), Look::new().min_w_40().flex_1()]))
                            .role(Role::Group)
                            .aria_label(text_of(&parent))
                            .children(
                                children_of(&parent).into_iter().map(|path| {
                                    ZoneRow::new(path.clone(), zones).key(key_of(&path))
                                }),
                            )
                    })),
            )
            .child(
                div()
                    .look(
                        Look::new()
                            .hairline_t()
                            .border_color(theme().border)
                            .px_4()
                            .py_2p5(),
                    )
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .text_color(theme().muted_foreground)
                                    .text_xs()
                                    .line_height(rems(1.0))
                                    .tabular(),
                            )
                            .role(Role::Status)
                            .child(zones.read().summary()),
                    ),
            )
    }
}
