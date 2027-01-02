pub mod data;
pub mod dom;
pub mod file_item;
pub mod file_list;
pub mod model;
pub mod move_dialog;
pub mod parts;
pub mod preview;
pub mod sidebar;
pub mod store;
pub mod toolbar;
pub mod uploads;

use gpui::{KeyDownEvent, Role};
use ndekoui_gpui::control::prevent_default;
use ndekoui_gpui::effect::{on_cleanup, start_interval, use_cleanup_effect};
use ndekoui_gpui::html;
use ndekoui_gpui::prelude::*;

use crate::components::hooks::use_is_narrow::use_is_narrow;
use crate::components::ui::inline_sheet::{InlineSheet, InlineSheetSide};
use crate::components::ui::live_region::LiveRegion;

use self::dom::{focus_later, has_command};
use self::file_item::start_renaming;
use self::file_list::FileList;
use self::model::{Appearance, first_cabinet};
use self::move_dialog::MoveDialog;
use self::parts::delete_selected;
use self::preview::Preview;
use self::sidebar::Sidebar;
use self::store::{Store, act};
use self::toolbar::{Toolbar, add_folder};
use self::uploads::Uploads;

const SHEETS_BELOW_REM: f64 = 56.0;

const TICK_MS: u64 = 160;

fn root_look() -> Look {
    Look::new()
        .bg(theme().background)
        .text_color(theme().foreground)
        .container()
        .h(vh(100.0))
        .min_h(rems(40.0))
        .w_full()
}

fn inert_of(is_inert: bool) -> Option<bool> {
    is_inert.then_some(true)
}

fn press_shortcut(store: Store, key: &str) -> bool {
    match key {
        "/" => focus_later("[data-file-search]".to_string()),
        "n" => add_folder(store),
        "u" => act(store, |cabinet| cabinet.start_upload()),
        "g" => act(store, |cabinet| cabinet.look = Appearance::Grid),
        "l" => act(store, |cabinet| cabinet.look = Appearance::List),
        "F2" => start_renaming(store),
        "Delete" | "Backspace" => delete_selected(store),
        _ => return false,
    }
    true
}

fn press_with_modifier(store: Store, key: &str, is_command: bool) -> bool {
    match (key, is_command) {
        ("a", true) => act(store, |cabinet| cabinet.select_all()),
        ("ArrowUp", _) => act(store, |cabinet| cabinet.go_up()),
        _ => return false,
    }
    true
}

pub struct App07 {
    key: Key,
}

component!(App07);
ndekoui_gpui::default_new!(App07);

#[allow(dead_code)]
impl App07 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for App07 {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let store: Store = use_signal(window, cx, first_cabinet);
        let narrow = use_is_narrow(window, cx, SHEETS_BELOW_REM);
        let is_uploading = use_memo(window, cx, {
            let store = store.clone();
            move || !store.read().uploads.is_empty()
        });
        let is_narrow = narrow.is_narrow();
        let is_nav_shown = is_narrow && store.read().is_nav_open;
        let is_preview_shown = is_narrow && store.read().is_preview_open;
        let is_covered = is_nav_shown || is_preview_shown;
        let message = store.read().message.clone();

        use_cleanup_effect(window, cx, {
            let store = store.clone();
            move || {
                if !is_uploading() {
                    return;
                }
                let beat = {
                    let store = store.clone();
                    move || act(store, |cabinet| cabinet.tick())
                };
                let timer = start_interval(beat, TICK_MS);
                on_cleanup(move || timer.clear());
            }
        });

        let press = {
            let store = store.clone();
            move |event: KeyDownEvent| {
                if store.peek().is_moving {
                    return;
                }
                let key = html::key_of(&event).to_string();
                let is_command = has_command(&event);
                let has_modifier = is_command || event.keystroke.modifiers.alt;
                let is_done = match has_modifier {
                    true => press_with_modifier(store, &key, is_command),
                    false => press_shortcut(store, &key),
                };
                if is_done {
                    prevent_default();
                }
            }
        };
        let close_nav = {
            let store = store.clone();
            move |()| {
                act(store, |cabinet| cabinet.is_nav_open = false);
                focus_later("[data-sheet-open=\"folders\"]".to_string());
            }
        };
        let close_preview = {
            let store = store.clone();
            move |()| {
                act(store, |cabinet| cabinet.is_preview_open = false);
                focus_later("[data-file][aria-pressed=\"true\"]".to_string());
            }
        };

        html::tag()
            .look(root_look())
            .tabindex(-1)
            .on_key_down(press)
            .child(
                div()
                    .look(Look::new().relative().flex().h_full().overflow_hidden())
                    .child(
                        html::tag()
                            .look(Look::new().flex().min_w_0().flex_1())
                            .inert(inert_of(is_covered).is_some())
                            .child(
                                div()
                                    .look(
                                        Look::new()
                                            .bg(theme().sidebar)
                                            .flex()
                                            .w_56()
                                            .flex_shrink_0()
                                            .p_2()
                                            .below_container(px(896.0), |look| look.hidden()),
                                    )
                                    .role(Role::Complementary)
                                    .aria_label("Places")
                                    .child(Sidebar::new(store)),
                            )
                            .child(
                                div()
                                    .look(
                                        Look::new().relative().flex().min_w_0().flex_1().flex_col(),
                                    )
                                    .role(Role::Main)
                                    .child(Toolbar::new(store))
                                    .child(FileList::new(store).is_narrow(is_narrow))
                                    .child(Uploads::new(store)),
                            )
                            .child(
                                div()
                                    .look(
                                        Look::new()
                                            .bg(theme().foreground.opacity(0.015))
                                            .flex()
                                            .w(rems(15.0))
                                            .flex_shrink_0()
                                            .p_3()
                                            .below_container(px(896.0), |look| look.hidden())
                                            .at_container(px(1152.0), |look| look.w_72()),
                                    )
                                    .role(Role::Complementary)
                                    .aria_label("Preview")
                                    .child(Preview::new(store)),
                            ),
                    )
                    .child(
                        InlineSheet::new()
                            .look(Look::new().at_container(px(896.0), |look| look.hidden()))
                            .name("folders")
                            .label("Folders")
                            .close_label("Close the folders")
                            .side(InlineSheetSide::Start)
                            .is_open(is_nav_shown)
                            .panel_look(Look::new().bg(theme().sidebar).gap_1().p_2())
                            .on_close(close_nav)
                            .when(is_narrow, |parent| parent.child(Sidebar::new(store))),
                    )
                    .child(
                        InlineSheet::new()
                            .look(Look::new().at_container(px(896.0), |look| look.hidden()))
                            .name("preview")
                            .label("Preview")
                            .close_label("Close the preview")
                            .side(InlineSheetSide::Bottom)
                            .is_open(is_preview_shown)
                            .panel_look(Look::new().max_h(relative(0.85)).p_3())
                            .on_close(close_preview)
                            .when(is_narrow, |parent| parent.child(Preview::new(store))),
                    )
                    .child(LiveRegion::new().message(message)),
            )
            .child(MoveDialog::new(store))
            .child(narrow.probe())
    }
}
