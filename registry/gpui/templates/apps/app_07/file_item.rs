use gpui::{ClickEvent, KeyDownEvent, Role};
use ndekoui_gpui::control::prevent_default;
use ndekoui_gpui::html;
use ndekoui_gpui::html::WebKey;
use ndekoui_gpui::icons::{
    EllipsisIcon, FolderOpenIcon, FoldersIcon, PencilIcon, StarIcon, TrashIcon,
};
use ndekoui_gpui::position::Align;
use ndekoui_gpui::prelude::*;

use crate::components::lib::words::count_of;
use crate::components::ui::button::{ButtonSize, ButtonVariant, button_variants};
use crate::components::ui::dropdown_menu::{
    DropdownMenu, DropdownMenuContent, DropdownMenuItem, DropdownMenuItemVariant,
    DropdownMenuSeparator, DropdownMenuTrigger,
};
use crate::components::ui::input::Input;

use super::dom::{focus_later, has_command, hold_typing};
use super::model::{Appearance, Item, Kind, size_words_of};
use super::parts::{Picture, delete_selected};
use super::store::{Store, act};

fn hit_look() -> Look {
    Look::new()
        .absolute()
        .inset_0()
        .cursor_pointer()
        .rounded(theme().radius_xl)
        .focus_visible(|look| look.ring(px(3.0), theme().ring.opacity(0.4)))
}

fn tile_look() -> Look {
    Look::new()
        .group("file")
        .relative()
        .flex()
        .flex_col()
        .gap_2()
        .rounded(theme().radius_xl)
        .p_2()
        .transition(Moves::COLORS, 150, Curve::Default)
        .hover(|look| look.bg(theme().foreground.opacity(0.03)))
        .when_data("chosen", |look| look.bg(theme().primary.opacity(0.1)))
}

fn row_look() -> Look {
    Look::new()
        .group("file")
        .relative()
        .flex()
        .min_h_12()
        .items_center()
        .gap_3()
        .rounded(theme().radius_xl)
        .px_2()
        .py_1p5()
        .transition(Moves::COLORS, 150, Curve::Default)
        .hover(|look| look.bg(theme().foreground.opacity(0.03)))
        .when_data("chosen", |look| look.bg(theme().primary.opacity(0.1)))
}

fn menu_look() -> Look {
    Look::new()
        .text_color(theme().muted_foreground)
        .size_7()
        .flex_shrink_0()
        .opacity(0.0)
        .group_hover("file", |look| look.opacity(1.0))
        .focus_visible(|look| look.opacity(1.0))
        .when_data("popup-open", |look| look.opacity(1.0))
}

fn star_name_of(is_starred: bool) -> &'static str {
    if is_starred {
        return "Remove the star";
    }
    "Add a star"
}

pub fn start_renaming(store: Store) {
    act(store, |cabinet| cabinet.start_renaming());
    focus_later("[data-rename]".to_string());
}

fn open_item(store: Store, id: u32) {
    act(store, |cabinet| cabinet.open(id));
    focus_later("[data-sheet-close=\"preview\"]".to_string());
}

pub fn focus_file(id: u32) {
    focus_later(format!("[data-file=\"{id}\"]"));
}

pub fn weight_words(store: Store, item: &Item) -> String {
    if item.kind == Kind::Folder {
        let count = store.read().count_in(item.id);
        return count_of(count, "item", None);
    }
    size_words_of(item.size)
}

struct RenameField {
    key: Key,
    store: Store,
    id: u32,
    name: String,
}

component!(RenameField);

impl RenameField {
    #[track_caller]
    pub fn new(store: Store) -> Self {
        Self {
            key: Key::here(),
            store,
            id: 0,
            name: String::new(),
        }
    }

    pub fn id(mut self, id: u32) -> Self {
        self.id = id;
        self
    }

    pub fn name(mut self, name: impl Into<String>) -> Self {
        self.name = name.into();
        self
    }
}

impl RenderOnce for RenameField {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            store, id, name, ..
        } = self;

        let typed = use_signal(window, cx, || name);
        let problem = store.read().name_problem(id, &typed.read());
        let commit = {
            let id = id.clone();
            let store = store.clone();
            let typed = typed.clone();
            move || {
                let is_renaming = store.peek().renaming == Some(id);
                if !is_renaming {
                    return;
                }
                let name = typed.peek().clone();
                let has_problem = store.peek().name_problem(id, &name).is_some();
                if has_problem {
                    return;
                }
                act(store, |cabinet| cabinet.rename(id, &name));
                focus_file(id);
            }
        };
        let leave = {
            let commit = commit.clone();
            let store = store.clone();
            move |_: ()| {
                commit();
                act(store, |cabinet| cabinet.renaming = None);
            }
        };
        let press = move |event: KeyDownEvent| {
            hold_typing(&event);
            if html::is_composing(&event) {
                return;
            }
            match html::key_of(&event) {
                WebKey::Enter => commit(),
                WebKey::Escape => {
                    act(store, |cabinet| cabinet.renaming = None);
                    focus_file(id);
                }
                _ => {}
            }
        };
        div()
            .look(
                Look::new()
                    .relative()
                    .z(10)
                    .flex()
                    .min_w_0()
                    .flex_1()
                    .flex_col()
                    .gap_1(),
            )
            .child(
                Input::new()
                    .look(Look::new().h_7().px_2().text_size(px(13.0)))
                    .data("rename", true)
                    .aria_label("New name")
                    .aria_invalid(problem.is_some())
                    .value(typed())
                    .on_value_change(move |name: String| typed.set(name))
                    .on_key_down(press)
                    .on_blur(leave),
            )
            .when_some(problem, |parent, text| {
                parent.child(
                    div()
                        .look(
                            Look::new()
                                .text_color(theme().destructive_ink)
                                .text_xs()
                                .line_height(rems(1.0)),
                        )
                        .role(Role::Alert)
                        .child(text),
                )
            })
    }
}

struct ItemMenu {
    key: Key,
    store: Store,
    item: Item,
    look: Look,
}

component!(ItemMenu);

impl ItemMenu {
    #[track_caller]
    pub fn new(store: Store, item: Item) -> Self {
        Self {
            key: Key::here(),
            store,
            item,
            look: Look::new(),
        }
    }

    pub fn look(mut self, look: Look) -> Self {
        self.look = look;
        self
    }
}

impl RenderOnce for ItemMenu {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self {
            store, item, look, ..
        } = self;

        let id = item.id;
        let trigger = button_variants(ButtonVariant::Ghost, ButtonSize::IconSm);
        let choose = {
            let id = id.clone();
            let store = store.clone();
            move || act(store, |cabinet| cabinet.select(id, false))
        };
        DropdownMenu::new()
            .child(
                DropdownMenuTrigger::new()
                    .look(cn([trigger, menu_look(), look]))
                    .aria_label(format!("More for {}", item.name))
                    .child(EllipsisIcon::new()),
            )
            .child(
                DropdownMenuContent::new()
                    .look(Look::new().w_48())
                    .align(Align::End)
                    .child(
                        DropdownMenuItem::new()
                            .on_click({
                                let id = id.clone();
                                let store = store.clone();
                                move |_| open_item(store, id)
                            })
                            .child(FolderOpenIcon::new())
                            .child("Open"),
                    )
                    .child(
                        DropdownMenuItem::new()
                            .on_click({
                                let choose = choose.clone();
                                let store = store.clone();
                                move |_| {
                                    choose();
                                    start_renaming(store);
                                }
                            })
                            .child(PencilIcon::new())
                            .child("Rename"),
                    )
                    .child(
                        DropdownMenuItem::new()
                            .on_click({
                                let choose = choose.clone();
                                let store = store.clone();
                                move |_| {
                                    choose();
                                    act(store, |cabinet| cabinet.start_moving());
                                }
                            })
                            .child(FoldersIcon::new())
                            .child("Move to folder"),
                    )
                    .child(
                        DropdownMenuItem::new()
                            .on_click({
                                let store = store.clone();
                                move |_| act(store, |cabinet| cabinet.toggle_star(id))
                            })
                            .child(StarIcon::new())
                            .child(star_name_of(item.is_starred)),
                    )
                    .child(DropdownMenuSeparator::new())
                    .child(
                        DropdownMenuItem::new()
                            .variant(DropdownMenuItemVariant::Destructive)
                            .on_click(move |_| {
                                choose();
                                delete_selected(store);
                            })
                            .child(TrashIcon::new())
                            .child("Delete"),
                    ),
            )
    }
}

struct ItemName {
    key: Key,
    store: Store,
    item: Item,
}

component!(ItemName);

impl ItemName {
    #[track_caller]
    pub fn new(store: Store, item: Item) -> Self {
        Self {
            key: Key::here(),
            store,
            item,
        }
    }
}

impl RenderOnce for ItemName {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self { store, item, .. } = self;

        let is_renaming = store.read().renaming == Some(item.id);
        if is_renaming {
            RenameField::new(store)
                .id(item.id)
                .name(item.name.clone())
                .into_any_element()
        } else {
            div()
                .look(
                    Look::new()
                        .flex()
                        .min_w_0()
                        .flex_1()
                        .items_center()
                        .gap_1p5()
                        .text_size(px(13.0))
                        .font_weight(FontWeight::MEDIUM),
                )
                .child(div().look(Look::new().truncate()).child(item.name.clone()))
                .when(item.is_starred, |parent| {
                    parent.child(
                        StarIcon::new().look(
                            Look::new()
                                .text_color(theme().warning_foreground)
                                .size_3()
                                .flex_shrink_0()
                                .using(|look, vars| look.fill(vars.current())),
                        ),
                    )
                })
                .into_any_element()
        }
    }
}

pub struct FileItem {
    key: Key,
    store: Store,
    item: Item,
    look: Appearance,
    is_narrow: bool,
}

component!(FileItem);

#[allow(dead_code)]
impl FileItem {
    #[track_caller]
    pub fn new(store: Store, item: Item, look: Appearance) -> Self {
        Self {
            key: Key::here(),
            store,
            item,
            look,
            is_narrow: false,
        }
    }

    pub fn is_narrow(mut self, is_narrow: bool) -> Self {
        self.is_narrow = is_narrow;
        self
    }
}

impl RenderOnce for FileItem {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self {
            store,
            item,
            look,
            is_narrow,
            ..
        } = self;

        let id = item.id;
        let is_chosen = store.read().is_selected(id);
        let weight = weight_words(store, &item);
        let press = {
            let id = id.clone();
            let store = store.clone();
            move |event: ClickEvent| {
                let modifiers = event.modifiers();
                let adds = modifiers.control || modifiers.platform || modifiers.shift;
                if is_narrow && !adds {
                    open_item(store, id);
                    return;
                }
                act(store, |cabinet| cabinet.select(id, adds));
            }
        };
        let press_key = {
            let id = id.clone();
            let store = store.clone();
            move |event: KeyDownEvent| {
                let opens = html::key_of(&event) == WebKey::Enter && !has_command(&event);
                if opens {
                    prevent_default();
                    open_item(store, id);
                }
            }
        };
        let hit = html::button()
            .look(hit_look())
            .data("file", true)
            .data(format!("file={id}"), true)
            .aria_label(format!("{}, {}, {weight}", item.name, item.kind.name()))
            .aria_pressed(is_chosen)
            .on_click(press)
            .on_double_click({
                let store = store.clone();
                move |_| open_item(store, id)
            })
            .on_key_down(press_key)
            .into_any_element();
        match look {
            Appearance::Grid => div()
                .look(tile_look())
                .data("chosen", is_chosen)
                .child(hit)
                .child(
                    div().look(Look::new().pointer_events_none()).child(
                        Picture::new(item.clone()).look(
                            Look::new()
                                .aspect_ratio(4.0 / 3.0)
                                .w_full()
                                .svg_look(|look| look.size_8()),
                        ),
                    ),
                )
                .child(
                    div()
                        .look(
                            Look::new()
                                .pointer_events_none()
                                .flex()
                                .min_w_0()
                                .items_start()
                                .gap_1()
                                .pl_1(),
                        )
                        .child(
                            div()
                                .look(Look::new().flex().min_w_0().flex_1().flex_col())
                                .child(ItemName::new(store, item.clone()))
                                .child(
                                    div()
                                        .look(
                                            Look::new()
                                                .text_color(theme().muted_foreground)
                                                .truncate()
                                                .text_xs()
                                                .line_height(rems(1.0))
                                                .tabular(),
                                        )
                                        .child(weight),
                                ),
                        )
                        .child(ItemMenu::new(store, item).look(Look::new().relative().z(10))),
                )
                .into_any_element(),
            Appearance::List => div()
                .look(row_look())
                .data("chosen", is_chosen)
                .child(hit)
                .child(
                    div()
                        .look(
                            Look::new()
                                .pointer_events_none()
                                .flex()
                                .min_w_0()
                                .flex_1()
                                .items_center()
                                .gap_3(),
                        )
                        .child(
                            Picture::new(item.clone()).look(
                                Look::new()
                                    .size_9()
                                    .flex_shrink_0()
                                    .svg_look(|look| look.size(rems(1.125))),
                            ),
                        )
                        .child(ItemName::new(store, item.clone()))
                        .child(
                            div()
                                .look(
                                    Look::new()
                                        .text_color(theme().muted_foreground)
                                        .w_24()
                                        .flex_shrink_0()
                                        .text_xs()
                                        .line_height(rems(1.0))
                                        .below_container(px(1024.0), |look| look.hidden()),
                                )
                                .child(item.kind.name()),
                        )
                        .child(
                            div()
                                .look(
                                    Look::new()
                                        .text_color(theme().muted_foreground)
                                        .w_20()
                                        .flex_shrink_0()
                                        .text_xs()
                                        .line_height(rems(1.0))
                                        .below_container(px(1024.0), |look| look.hidden()),
                                )
                                .child(item.changed),
                        )
                        .child(
                            div()
                                .look(
                                    Look::new()
                                        .text_color(theme().muted_foreground)
                                        .w_16()
                                        .flex_shrink_0()
                                        .text_right()
                                        .text_xs()
                                        .line_height(rems(1.0))
                                        .tabular(),
                                )
                                .child(weight),
                        ),
                )
                .child(ItemMenu::new(store, item).look(Look::new().relative().z(10)))
                .into_any_element(),
        }
    }
}
