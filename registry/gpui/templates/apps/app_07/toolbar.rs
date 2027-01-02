use gpui::{KeyDownEvent, Role};
use ndekoui_gpui::drawing::{RenderRoots, Roots, roots};
use ndekoui_gpui::html;
use ndekoui_gpui::html::WebKey;
use ndekoui_gpui::icons::{
    ArrowUpDownIcon, ChevronRightIcon, FolderPlusIcon, FoldersIcon, MenuIcon, SearchIcon,
    TrashIcon, UploadIcon, XIcon,
};
use ndekoui_gpui::position::Align;
use ndekoui_gpui::prelude::*;

use crate::components::lib::words::count_of;
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant, button_variants};
use crate::components::ui::dropdown_menu::{
    DropdownMenu, DropdownMenuContent, DropdownMenuRadioGroup, DropdownMenuRadioItem,
    DropdownMenuTrigger,
};
use crate::components::ui::input::Input;
use crate::components::ui::segments::{Segment, Segments};

use super::data::HOME;
use super::dom::{focus_later, hold_typing};
use super::model::{Appearance, Order, Place};
use super::parts::delete_selected;
use super::store::{Store, act};

fn crumb_look() -> Look {
    Look::new()
        .text_color(theme().muted_foreground)
        .min_w_0()
        .cursor_pointer()
        .truncate()
        .rounded(theme().radius_md)
        .px_1p5()
        .py_1()
        .text_sm()
        .line_height(rems(1.25))
        .font_weight(FontWeight::MEDIUM)
        .transition(Moves::COLORS, 150, Curve::Default)
        .hover(|look| look.text_color(theme().foreground))
        .focus_visible(|look| look.ring(px(3.0), theme().ring.opacity(0.4)))
        .when_data("aria-current", |look| look.text_color(theme().foreground))
}

fn look_name_of(look: Appearance) -> &'static str {
    match look {
        Appearance::Grid => "grid",
        Appearance::List => "list",
    }
}

fn look_from(value: &str) -> Appearance {
    if value == "list" {
        return Appearance::List;
    }
    Appearance::Grid
}

fn order_name_of(order: Order) -> &'static str {
    match order {
        Order::Name => "name",
        Order::Kind => "kind",
        Order::Largest => "largest",
    }
}

fn order_from(value: &str) -> Order {
    match value {
        "kind" => Order::Kind,
        "largest" => Order::Largest,
        _ => Order::Name,
    }
}

fn open_nav(store: Store) {
    act(store, |cabinet| cabinet.is_nav_open = true);
    focus_later("[data-sheet-close=\"folders\"]".to_string());
}

pub fn add_folder(store: Store) {
    act(store, |cabinet| cabinet.add_folder());
    focus_later("[data-rename]".to_string());
}

struct Trail {
    key: Key,
    store: Store,
}

component!(Trail);

impl Trail {
    #[track_caller]
    pub fn new(store: Store) -> Self {
        Self {
            key: Key::here(),
            store,
        }
    }
}

impl RenderOnce for Trail {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self { store, .. } = self;

        let cabinet = store.read();
        let is_searching = !cabinet.query.trim().is_empty();
        let is_starred = cabinet.place == Place::Starred;
        let trail = cabinet.trail();
        let last = trail.last().copied();
        div()
            .look(Look::new().min_w_0().flex_1())
            .role(Role::Navigation)
            .aria_label("Where you are")
            .map(|parent| {
                if is_searching || is_starred {
                    return parent.child(
                        div()
                            .look(
                                Look::new()
                                    .truncate()
                                    .px_1p5()
                                    .text_sm()
                                    .line_height(rems(1.25))
                                    .font_weight(FontWeight::MEDIUM),
                            )
                            .child(cabinet.title()),
                    );
                }
                parent.child(
                    div()
                        .look(Look::new().flex().min_w_0().items_center())
                        .role(Role::List)
                        .children(trail.into_iter().map(|folder| {
                            div()
                                .id(folder.to_string())
                                .look(Look::new().flex().min_w_0().items_center())
                                .when(folder != HOME, |parent| {
                                    parent.child(
                                        ChevronRightIcon::new().look(
                                            Look::new()
                                                .text_color(theme().muted_foreground)
                                                .size_3p5()
                                                .flex_shrink_0(),
                                        ),
                                    )
                                })
                                .child(
                                    html::button()
                                        .look(crumb_look())
                                        .when(Some(folder) == last, |parent| {
                                            parent.aria_current("page")
                                        })
                                        .on_click({
                                            let folder = folder.clone();
                                            let store = store.clone();
                                            move |_| {
                                                act(store, |cabinet| {
                                                    cabinet.go_to(Place::Folder(folder))
                                                })
                                            }
                                        })
                                        .child(cabinet.name_of(folder)),
                                )
                        })),
                )
            })
    }
}

struct SearchField {
    key: Key,
    store: Store,
}

component!(SearchField);

impl SearchField {
    #[track_caller]
    pub fn new(store: Store) -> Self {
        Self {
            key: Key::here(),
            store,
        }
    }
}

impl RenderOnce for SearchField {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self { store, .. } = self;

        let query = store.read().query.clone();
        let press = {
            let store = store.clone();
            move |event: KeyDownEvent| {
                hold_typing(&event);
                if html::key_of(&event) == WebKey::Escape {
                    act(store, |cabinet| cabinet.search(String::new()));
                }
            }
        };
        div()
            .look(
                Look::new()
                    .relative()
                    .w_full()
                    .at_container(px(1152.0), |look| look.w_56()),
            )
            .child(
                SearchIcon::new().look(
                    Look::new()
                        .text_color(theme().muted_foreground)
                        .pointer_events_none()
                        .absolute()
                        .left_2p5()
                        .top_1_2()
                        .size_4()
                        .translate_y(relative(-0.5)),
                ),
            )
            .child(
                Input::new()
                    .look(Look::new().h_9().pl_8())
                    .r#type("search")
                    .data("file-search", true)
                    .aria_label("Search all files")
                    .placeholder("Search all files")
                    .value(query)
                    .on_value_change(move |query: String| {
                        act(store, |cabinet| cabinet.search(query))
                    })
                    .on_key_down(press),
            )
    }
}

struct OrderMenu {
    key: Key,
    store: Store,
}

component!(OrderMenu);

impl OrderMenu {
    #[track_caller]
    pub fn new(store: Store) -> Self {
        Self {
            key: Key::here(),
            store,
        }
    }
}

impl RenderOnce for OrderMenu {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self { store, .. } = self;

        let trigger = button_variants(ButtonVariant::Ghost, ButtonSize::IconSm);
        let order = store.read().order;
        let change = move |value: String| {
            let order = order_from(&value);
            act(store, |cabinet| cabinet.order = order);
        };
        DropdownMenu::new()
            .child(
                DropdownMenuTrigger::new()
                    .look(trigger)
                    .aria_label("Sort the files")
                    .child(ArrowUpDownIcon::new()),
            )
            .child(
                DropdownMenuContent::new()
                    .look(Look::new().w(rems(11.0)))
                    .align(Align::End)
                    .child(
                        DropdownMenuRadioGroup::new()
                            .value(order_name_of(order))
                            .on_value_change(change)
                            .child(DropdownMenuRadioItem::new().value("name").child("By name"))
                            .child(DropdownMenuRadioItem::new().value("kind").child("By kind"))
                            .child(
                                DropdownMenuRadioItem::new()
                                    .value("largest")
                                    .child("Largest first"),
                            ),
                    ),
            )
    }
}

struct Selection {
    key: Key,
    store: Store,
}

roots!(Selection);

impl Selection {
    #[track_caller]
    pub fn new(store: Store) -> Self {
        Self {
            key: Key::here(),
            store,
        }
    }
}

impl RenderRoots for Selection {
    fn render_roots(self, _: &mut Window, _: &mut App) -> Roots {
        let Self { store, .. } = self;

        let count = store.read().selected.len();
        Roots::new()
            .child(
                div()
                    .look(
                        Look::new()
                            .min_w_0()
                            .flex_1()
                            .truncate()
                            .px_1p5()
                            .text_size(px(13.0))
                            .tabular(),
                    )
                    .child(format!("{count} selected")),
            )
            .child(
                Button::new()
                    .variant(ButtonVariant::Ghost)
                    .size(ButtonSize::Sm)
                    .on_click({
                        let store = store.clone();
                        move |_| act(store, |cabinet| cabinet.start_moving())
                    })
                    .child(FoldersIcon::new())
                    .child("Move"),
            )
            .child(
                Button::new()
                    .variant(ButtonVariant::Ghost)
                    .size(ButtonSize::Sm)
                    .on_click({
                        let store = store.clone();
                        move |_| delete_selected(store)
                    })
                    .child(TrashIcon::new())
                    .child("Delete"),
            )
            .child(
                Button::new()
                    .variant(ButtonVariant::Ghost)
                    .size(ButtonSize::IconSm)
                    .aria_label("Clear the selection")
                    .on_click(move |_| act(store, |cabinet| cabinet.clear_selection()))
                    .child(XIcon::new()),
            )
    }
}

pub struct Toolbar {
    key: Key,
    store: Store,
}

component!(Toolbar);

#[allow(dead_code)]
impl Toolbar {
    #[track_caller]
    pub fn new(store: Store) -> Self {
        Self {
            key: Key::here(),
            store,
        }
    }
}

impl RenderOnce for Toolbar {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self { store, .. } = self;

        let cabinet = store.read();
        let count = count_of(cabinet.shown().len(), "item", None);
        let has_several = cabinet.selected.len() > 1;
        let segments = vec![Segment::new("grid", "Grid"), Segment::new("list", "List")];
        let change = {
            let store = store.clone();
            move |value: String| {
                let look = look_from(&value);
                act(store, |cabinet| cabinet.look = look);
            }
        };
        div()
            .look(
                Look::new()
                    .flex()
                    .flex_shrink_0()
                    .flex_col()
                    .gap_2()
                    .px_3()
                    .pt_3()
                    .pb_2()
                    .at_container(px(896.0), |look| look.px_4()),
            )
            .child(
                div()
                    .look(
                        Look::new()
                            .flex()
                            .flex_wrap()
                            .items_center()
                            .gap_2()
                            .at_container(px(1152.0), |look| look.flex_nowrap()),
                    )
                    .child(
                        Button::new()
                            .look(Look::new().at_container(px(896.0), |look| look.hidden()))
                            .variant(ButtonVariant::Ghost)
                            .size(ButtonSize::IconSm)
                            .aria_label("Open the folders")
                            .data("sheet-open=folders", true)
                            .on_click({
                                let store = store.clone();
                                move |_| open_nav(store)
                            })
                            .child(MenuIcon::new()),
                    )
                    .child(Trail::new(store))
                    .child(
                        Button::new()
                            .variant(ButtonVariant::Outline)
                            .size(ButtonSize::Sm)
                            .on_click({
                                let store = store.clone();
                                move |_| add_folder(store)
                            })
                            .child(FolderPlusIcon::new())
                            .child("New folder"),
                    )
                    .child(
                        Button::new()
                            .size(ButtonSize::Sm)
                            .on_click({
                                let store = store.clone();
                                move |_| act(store, |cabinet| cabinet.start_upload())
                            })
                            .child(UploadIcon::new())
                            .child("Upload"),
                    )
                    .child(SearchField::new(store)),
            )
            .child(
                div()
                    .look(Look::new().flex().h_9().items_center().gap_1())
                    .map(|parent| {
                        if has_several {
                            return parent.children(Selection::new(store).roots(window, cx));
                        }
                        parent
                            .child(
                                div()
                                    .look(
                                        Look::new()
                                            .text_color(theme().muted_foreground)
                                            .flex_1()
                                            .px_1p5()
                                            .text_size(px(13.0))
                                            .tabular(),
                                    )
                                    .child(count),
                            )
                            .child(OrderMenu::new(store))
                            .child(
                                Segments::new()
                                    .label("Show files as")
                                    .value(look_name_of(cabinet.look))
                                    .segments(segments)
                                    .on_value_change(change),
                            )
                    }),
            )
    }
}
