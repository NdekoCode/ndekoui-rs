use gpui::Role;
use ndekoui_gpui::css::css_color;
use ndekoui_gpui::html;
use ndekoui_gpui::icons::{FolderIcon, HouseIcon, StarIcon};
use ndekoui_gpui::prelude::*;

use super::data::{HOME, STORAGE_KB};
use super::dom::focus_later;
use super::model::{KINDS, Place, size_words_of};
use super::parts::icon_of;
use super::store::{Store, act};

fn link_look() -> Look {
    Look::new()
        .flex()
        .h_8()
        .w_full()
        .min_w_0()
        .cursor_pointer()
        .items_center()
        .gap_2()
        .rounded(theme().radius_md)
        .px_2()
        .text_left()
        .text_size(px(13.0))
        .transition(Moves::COLORS, 150, Curve::Default)
        .hover(|look| look.bg(theme().foreground.opacity(0.04)))
        .focus_visible(|look| look.ring(px(3.0), theme().ring.opacity(0.4)))
        .when_data("aria-current", |look| {
            look.bg(theme().primary.opacity(0.1))
                .text_color(theme().primary_ink)
        })
        .svg_look(|look| look.size_4().flex_shrink_0())
}

fn indent_of(depth: usize) -> Look {
    Look::new().pl(px((depth as f64 * 0.75 + 0.5) as f32 * 16.0))
}

fn show_place(store: Store, place: Place) {
    act(store, |cabinet| cabinet.go_to(place));
    focus_later("[data-sheet-open=\"folders\"]".to_string());
}

struct PlaceLink {
    key: Key,
    store: Store,
    place: Place,
    name: String,
    depth: usize,
    children: Vec<AnyElement>,
}

component!(PlaceLink);

impl PlaceLink {
    #[track_caller]
    pub fn new(store: Store, place: Place) -> Self {
        Self {
            key: Key::here(),
            store,
            place,
            name: String::new(),
            depth: 0,
            children: Vec::new(),
        }
    }

    pub fn name(mut self, name: impl Into<String>) -> Self {
        self.name = name.into();
        self
    }

    pub fn depth(mut self, depth: usize) -> Self {
        self.depth = depth;
        self
    }
}

impl ParentElement for PlaceLink {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.children.extend(elements);
    }
}

impl RenderOnce for PlaceLink {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self {
            store,
            place,
            name,
            depth,
            children,
            ..
        } = self;

        let is_here = store.read().place == place;
        div().child(
            html::button()
                .look(cn([link_look(), indent_of(depth)]))
                .when(is_here, |parent| parent.aria_current("page"))
                .on_click(move |_| show_place(store, place))
                .children(children)
                .child(div().look(Look::new().truncate()).child(name)),
        )
    }
}

struct Storage {
    key: Key,
    store: Store,
}

component!(Storage);

impl Storage {
    #[track_caller]
    pub fn new(store: Store) -> Self {
        Self {
            key: Key::here(),
            store,
        }
    }
}

impl RenderOnce for Storage {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self { store, .. } = self;

        let cabinet = store.read();
        let used = size_words_of(cabinet.used());
        let total = size_words_of(STORAGE_KB);
        div()
            .look(
                Look::new()
                    .bg(theme().card)
                    .ring(theme().hairline, theme().border)
                    .flex()
                    .flex_shrink_0()
                    .flex_col()
                    .gap_2p5()
                    .rounded(theme().radius_xl)
                    .p_3()
                    .shadow_css(&[BoxShadow::new(px(0.0), px(1.0), black().opacity(0.04))
                        .blur_radius(px(2.0))]),
            )
            .child(
                div()
                    .look(Look::new().flex().flex_col())
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .text_size(px(13.0))
                                    .font_weight(FontWeight::MEDIUM),
                            )
                            .child("Storage"),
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
                            .child(format!("{used} of {total} used")),
                    ),
            )
            .child(
                div()
                    .look(
                        Look::new()
                            .bg(theme().foreground.opacity(0.06))
                            .flex()
                            .h_2()
                            .gap_px()
                            .overflow_hidden()
                            .rounded_full(),
                    )
                    .data("aria-hidden", true)
                    .children(KINDS.into_iter().map(|kind| {
                        div().id(kind.name()).look(cn([
                            Look::new().h_full(),
                            Look::new()
                                .w(relative(cabinet.share_of(kind) as f32 / 100.0))
                                .bg(css_color(kind.color())),
                        ]))
                    })),
            )
            .child(
                div()
                    .look(Look::new().flex().flex_col().gap_1())
                    .role(Role::List)
                    .children(KINDS.into_iter().map(|kind| {
                        div()
                            .id(kind.name())
                            .look(cn([
                                Look::new()
                                    .flex()
                                    .items_center()
                                    .gap_2()
                                    .text_xs()
                                    .line_height(rems(1.0))
                                    .svg_look(|look| {
                                        look.size_3p5()
                                            .using(|look, vars| look.text_color(vars.color("kind")))
                                    }),
                                Look::new().var("kind", css_color(kind.color())),
                            ]))
                            .child((icon_of(kind)).draw().into_any_element())
                            .child(div().look(Look::new().flex_1()).child(kind.plural()))
                            .child(
                                div()
                                    .look(
                                        Look::new().text_color(theme().muted_foreground).tabular(),
                                    )
                                    .child(size_words_of(cabinet.used_by(kind))),
                            )
                    })),
            )
    }
}

pub struct Sidebar {
    key: Key,
    store: Store,
}

component!(Sidebar);

#[allow(dead_code)]
impl Sidebar {
    #[track_caller]
    pub fn new(store: Store) -> Self {
        Self {
            key: Key::here(),
            store,
        }
    }
}

impl RenderOnce for Sidebar {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self { store, .. } = self;

        let cabinet = store.read();
        let folders = cabinet.folder_tree().into_iter().skip(1);
        let folders: Vec<(u32, usize)> = folders.collect();
        div()
            .look(
                Look::new()
                    .flex()
                    .min_h_0()
                    .w_full()
                    .flex_1()
                    .flex_col()
                    .gap_4(),
            )
            .child(
                div()
                    .look(Look::new().min_h_0().flex_1().overflow_y_scroll().p_1())
                    .role(Role::Navigation)
                    .aria_label("Folders")
                    .child(
                        div()
                            .look(Look::new().flex().flex_col().gap_px())
                            .role(Role::List)
                            .child(
                                PlaceLink::new(store, Place::Folder(HOME))
                                    .name("My files")
                                    .depth(0)
                                    .child(HouseIcon::new()),
                            )
                            .child(
                                PlaceLink::new(store, Place::Starred)
                                    .name("Starred")
                                    .depth(0)
                                    .child(StarIcon::new()),
                            ),
                    )
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .text_color(theme().muted_foreground)
                                    .px_2()
                                    .pt_4()
                                    .pb_1()
                                    .text_xs()
                                    .line_height(rems(1.0))
                                    .font_weight(FontWeight::MEDIUM),
                            )
                            .child("Folders"),
                    )
                    .child(
                        div()
                            .look(Look::new().flex().flex_col().gap_px())
                            .role(Role::List)
                            .children(folders.into_iter().map(|(id, depth)| {
                                PlaceLink::new(store, Place::Folder(id))
                                    .key(id.to_string())
                                    .name(cabinet.name_of(id))
                                    .depth(depth - 1)
                                    .child(FolderIcon::new())
                            })),
                    ),
            )
            .child(Storage::new(store))
    }
}
