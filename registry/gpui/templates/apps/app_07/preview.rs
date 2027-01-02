use ndekoui_gpui::drawing::{RenderRoots, Roots, roots};
use ndekoui_gpui::icons::{FoldersIcon, PencilIcon, StarIcon, TrashIcon};
use ndekoui_gpui::prelude::*;

use crate::components::lib::words::count_of;
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};

use super::file_item::start_renaming;
use super::model::{Item, Kind, size_words_of};
use super::parts::{Picture, delete_selected};
use super::store::{Store, act};

struct Fact {
    key: Key,
    label: &'static str,
    value: String,
}

component!(Fact);

impl Fact {
    #[track_caller]
    pub fn new() -> Self {
        Self {
            key: Key::here(),
            label: "",
            value: String::new(),
        }
    }

    pub fn label(mut self, label: &'static str) -> Self {
        self.label = label;
        self
    }

    pub fn value(mut self, value: impl Into<String>) -> Self {
        self.value = value.into();
        self
    }
}

impl RenderOnce for Fact {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self { label, value, .. } = self;

        div()
            .look(
                Look::new()
                    .flex()
                    .items_baseline()
                    .justify_between()
                    .gap_3()
                    .py_1p5()
                    .text_size(px(13.0)),
            )
            .child(
                div()
                    .look(Look::new().text_color(theme().muted_foreground))
                    .child(label),
            )
            .child(
                div()
                    .look(Look::new().min_w_0().truncate().tabular())
                    .child(value),
            )
    }
}

struct Actions {
    key: Key,
    store: Store,
    item: Item,
}

component!(Actions);

impl Actions {
    #[track_caller]
    pub fn new(store: Store, item: Item) -> Self {
        Self {
            key: Key::here(),
            store,
            item,
        }
    }
}

impl RenderOnce for Actions {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self { store, item, .. } = self;

        let id = item.id;
        div()
            .look(Look::new().flex().items_center().gap_1())
            .child(
                Button::new()
                    .look(Look::new().flex_1())
                    .variant(ButtonVariant::Outline)
                    .size(ButtonSize::Sm)
                    .on_click({
                        let store = store.clone();
                        move |_| {
                            act(store, |cabinet| cabinet.is_preview_open = false);
                            start_renaming(store);
                        }
                    })
                    .child(PencilIcon::new())
                    .child("Rename"),
            )
            .child(
                Button::new()
                    .look(Look::new().when_data("aria-pressed", |look| {
                        look.text_color(theme().warning_foreground)
                            .svg_look(|look| look.using(|look, vars| look.fill(vars.current())))
                    }))
                    .variant(ButtonVariant::Ghost)
                    .size(ButtonSize::IconSm)
                    .aria_label("Star")
                    .aria_pressed(item.is_starred)
                    .on_click({
                        let store = store.clone();
                        move |_| act(store, |cabinet| cabinet.toggle_star(id))
                    })
                    .child(StarIcon::new()),
            )
            .child(
                Button::new()
                    .variant(ButtonVariant::Ghost)
                    .size(ButtonSize::IconSm)
                    .aria_label("Move to folder")
                    .on_click({
                        let store = store.clone();
                        move |_| act(store, |cabinet| cabinet.start_moving())
                    })
                    .child(FoldersIcon::new()),
            )
            .child(
                Button::new()
                    .variant(ButtonVariant::Ghost)
                    .size(ButtonSize::IconSm)
                    .aria_label("Delete")
                    .on_click(move |_| delete_selected(store))
                    .child(TrashIcon::new()),
            )
    }
}

struct OneItem {
    key: Key,
    store: Store,
    item: Item,
}

roots!(OneItem);

impl OneItem {
    #[track_caller]
    pub fn new(store: Store, item: Item) -> Self {
        Self {
            key: Key::here(),
            store,
            item,
        }
    }
}

impl RenderRoots for OneItem {
    fn render_roots(self, _: &mut Window, _: &mut App) -> Roots {
        let Self { store, item, .. } = self;

        let cabinet = store.read();
        let is_folder = item.kind == Kind::Folder;
        let inside = count_of(cabinet.count_in(item.id), "item", None);
        Roots::new()
            .child(
                Picture::new(item.clone()).look(
                    Look::new()
                        .aspect_ratio(4.0 / 3.0)
                        .w_full()
                        .flex_shrink_0()
                        .rounded(theme().radius_xl)
                        .svg_look(|look| look.size_12()),
                ),
            )
            .child(
                div()
                    .look(Look::new().flex().flex_col().gap_0p5())
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .text_size(px(15.0))
                                    .font_weight(FontWeight::SEMIBOLD)
                                    .balance(),
                            )
                            .child(item.name.clone()),
                    )
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .text_color(theme().muted_foreground)
                                    .text_xs()
                                    .line_height(rems(1.0)),
                            )
                            .child(item.kind.name()),
                    ),
            )
            .child(Actions::new(store, item.clone()))
            .when(!item.excerpt.is_empty(), |parent| {
                parent.child(
                    div()
                        .look(
                            Look::new()
                                .bg(theme().foreground.opacity(0.04))
                                .rounded(theme().radius_lg)
                                .p_3()
                                .text_size(px(13.0))
                                .line_height(rems(1.25)),
                        )
                        .child(item.excerpt),
                )
            })
            .child(
                div()
                    .look(
                        Look::new()
                            .children_look(|look| {
                                look.not_last(|look| {
                                    look.border_b(px(1.0))
                                        .border_color(theme().border.opacity(0.6))
                                })
                            })
                            .flex()
                            .flex_col(),
                    )
                    .child(
                        Fact::new()
                            .label("Size")
                            .value(size_words_of(cabinet.weight_of(&item))),
                    )
                    .when(is_folder, |parent| {
                        parent.child(Fact::new().label("Holds").value(inside))
                    })
                    .child(Fact::new().label("Changed").value(item.changed.to_string()))
                    .child(
                        Fact::new()
                            .label("Kept in")
                            .value(cabinet.name_of(item.parent)),
                    ),
            )
    }
}

pub struct Preview {
    key: Key,
    store: Store,
}

component!(Preview);

#[allow(dead_code)]
impl Preview {
    #[track_caller]
    pub fn new(store: Store) -> Self {
        Self {
            key: Key::here(),
            store,
        }
    }
}

impl RenderOnce for Preview {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self { store, .. } = self;

        let cabinet = store.read();
        let only = cabinet.only_selected().cloned();
        let count = cabinet.selected.len();
        let chosen = cabinet.selected.iter().filter_map(|id| cabinet.item(*id));
        let weight: u32 = chosen.map(|item| cabinet.weight_of(item)).sum();
        div()
            .look(
                Look::new()
                    .flex()
                    .min_h_0()
                    .w_full()
                    .flex_1()
                    .flex_col()
                    .gap_4()
                    .overflow_y_scroll()
                    .p_1(),
            )
            .map(|parent| {
                if let Some(item) = only {
                    return parent.children(OneItem::new(store, item).roots(window, cx));
                }
                if count > 1 {
                    return parent
                        .child(
                            div()
                                .look(
                                    Look::new()
                                        .text_size(px(15.0))
                                        .font_weight(FontWeight::SEMIBOLD),
                                )
                                .child(count_of(count, "item", None)),
                        )
                        .child(
                            div()
                                .look(
                                    Look::new()
                                        .text_color(theme().muted_foreground)
                                        .text_size(px(13.0))
                                        .tabular(),
                                )
                                .child(format!("{} together", size_words_of(weight))),
                        );
                }
                parent
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .text_size(px(15.0))
                                    .font_weight(FontWeight::SEMIBOLD),
                            )
                            .child("Nothing selected"),
                    )
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .text_color(theme().muted_foreground)
                                    .text_size(px(13.0))
                                    .balance(),
                            )
                            .child(
                                "Choose a file to see what it holds. Press Enter to open a folder.",
                            ),
                    )
            })
    }
}
