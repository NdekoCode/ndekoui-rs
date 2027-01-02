use gpui::{KeyDownEvent, Role};
use ndekoui_gpui::control::prevent_default;
use ndekoui_gpui::html;
use ndekoui_gpui::html::WebKey;
use ndekoui_gpui::icons::{FolderOpenIcon, SearchIcon};
use ndekoui_gpui::motion::use_measured_size;
use ndekoui_gpui::prelude::*;

use super::dom::has_command;
use super::file_item::{FileItem, focus_file};
use super::model::{Appearance, Place};
use super::store::{Store, act};

const TILE_PX: f64 = 144.0;

const GAP_PX: f64 = 8.0;

fn list_look_of(look: Appearance) -> Look {
    match look {
        Appearance::Grid => Look::new().grid().grid_fill(rems(9.0)).gap_2(),
        Appearance::List => Look::new().flex().flex_col().gap_px(),
    }
}

fn columns_of(look: Appearance, width: f64) -> i32 {
    match look {
        Appearance::Grid => {
            let columns = ((width + GAP_PX) / (TILE_PX + GAP_PX)).floor();
            columns.max(1.0) as i32
        }
        Appearance::List => 1,
    }
}

fn step_of(key: &WebKey, columns: i32) -> Option<i32> {
    match key {
        WebKey::ArrowLeft => Some(-1),
        WebKey::ArrowRight => Some(1),
        WebKey::ArrowUp => Some(-columns),
        WebKey::ArrowDown => Some(columns),
        _ => None,
    }
}

struct Nothing {
    key: Key,
    store: Store,
}

component!(Nothing);

impl Nothing {
    #[track_caller]
    pub fn new(store: Store) -> Self {
        Self {
            key: Key::here(),
            store,
        }
    }
}

impl RenderOnce for Nothing {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self { store, .. } = self;

        let query = store.read().query.trim().to_string();
        let place = store.read().place;
        let (title, hint) = match place {
            Place::Starred => ("Nothing starred yet", "Add a star from the menu of a file."),
            Place::Folder(_) => ("This folder is empty", "Upload files or move some here."),
        };
        div()
            .look(
                Look::new()
                    .text_color(theme().muted_foreground)
                    .flex()
                    .flex_1()
                    .flex_col()
                    .items_center()
                    .justify_center()
                    .gap_1()
                    .p_6()
                    .text_center(),
            )
            .map(|parent| {
                if query.is_empty() {
                    return parent
                        .child(FolderOpenIcon::new().look(Look::new().mb_2().size_6()))
                        .child(
                            div()
                                .look(
                                    Look::new()
                                        .text_color(theme().foreground)
                                        .text_sm()
                                        .line_height(rems(1.25))
                                        .font_weight(FontWeight::MEDIUM),
                                )
                                .child(title),
                        )
                        .child(div().look(Look::new().text_size(px(13.0))).child(hint));
                }
                parent
                    .child(SearchIcon::new().look(Look::new().mb_2().size_6()))
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .text_color(theme().foreground)
                                    .text_sm()
                                    .line_height(rems(1.25))
                                    .font_weight(FontWeight::MEDIUM),
                            )
                            .child(format!("No file called {query}")),
                    )
                    .child(
                        div()
                            .look(Look::new().text_size(px(13.0)))
                            .child("Try a shorter word."),
                    )
            })
    }
}

pub struct FileList {
    key: Key,
    store: Store,
    is_narrow: bool,
}

component!(FileList);

#[allow(dead_code)]
impl FileList {
    #[track_caller]
    pub fn new(store: Store) -> Self {
        Self {
            key: Key::here(),
            store,
            is_narrow: false,
        }
    }

    pub fn is_narrow(mut self, is_narrow: bool) -> Self {
        self.is_narrow = is_narrow;
        self
    }
}

impl RenderOnce for FileList {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            store, is_narrow, ..
        } = self;

        let measured = use_measured_size(window, cx);
        let cabinet = store.read();
        let items = cabinet.shown();
        let look = cabinet.look;
        let press = {
            let look = look.clone();
            let measured = measured.clone();
            let store = store.clone();
            move |event: KeyDownEvent| {
                let is_ignored = has_command(&event) || event.keystroke.modifiers.alt;
                if is_ignored {
                    return;
                }
                let width = measured.size().map_or(0.0, |size| size.width);
                let columns = columns_of(look, width);
                let Some(step) = step_of(&html::key_of(&event), columns) else {
                    return;
                };
                prevent_default();
                let mut next = None;
                act(store, |cabinet| next = cabinet.step(step));
                if let Some(id) = next {
                    focus_file(id);
                }
            }
        };
        div()
            .look(
                Look::new()
                    .flex()
                    .min_h_0()
                    .flex_1()
                    .flex_col()
                    .overflow_y_scroll()
                    .px_2()
                    .pb_24()
                    .at_container(px(896.0), |look| look.px_3()),
            )
            .map(|parent| {
                if items.is_empty() {
                    return parent.child(Nothing::new(store));
                }
                parent.child(
                    html::tag()
                        .look(list_look_of(look))
                        .role(Role::List)
                        .aria_label(cabinet.title())
                        .on_key_down(press)
                        .children(items.into_iter().map(|item| {
                            FileItem::new(store, item.clone(), look)
                                .key(item.id.to_string())
                                .is_narrow(is_narrow)
                        }))
                        .child(measured.probe()),
                )
            })
    }
}
