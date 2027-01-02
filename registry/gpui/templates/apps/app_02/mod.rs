pub mod block_row;
pub mod data;
pub mod dom;
pub mod editor;
pub mod folders;
pub mod model;
pub mod note_list;
pub mod store;

use gpui::{KeyDownEvent, Role};
use ndekoui_gpui::control::prevent_default;
use ndekoui_gpui::html;
use ndekoui_gpui::prelude::*;

use crate::components::hooks::use_is_narrow::use_is_narrow;
use crate::components::ui::alert_dialog::{
    AlertDialog, AlertDialogAction, AlertDialogCancel, AlertDialogContent, AlertDialogDescription,
    AlertDialogFooter, AlertDialogHeader, AlertDialogTitle,
};
use crate::components::ui::button::ButtonVariant;
use crate::components::ui::inline_sheet::{InlineSheet, InlineSheetSide};
use crate::components::ui::live_region::LiveRegion;

use self::dom::{Caret, focus_later, has_command};
use self::editor::Editor;
use self::folders::Folders;
use self::model::{Doomed, View, first_notebook};
use self::note_list::{NoteList, write_note};
use self::store::{Store, act};

const SHEETS_BELOW_REM: f64 = 56.0;

fn root_look() -> Look {
    Look::new()
        .bg(theme().background)
        .text_color(theme().foreground)
        .container()
        .h(vh(100.0))
        .min_h(rems(40.0))
        .w_full()
}

fn list_look() -> Look {
    Look::new()
        .bg(theme().foreground.opacity(0.015))
        .min_h_0()
        .w_full()
        .flex_shrink_0()
        .at_container(px(896.0), |look| look.flex().w_72())
}

fn reader_look() -> Look {
    Look::new()
        .bg(theme().card)
        .min_h_0()
        .min_w_0()
        .flex_1()
        .flex_col()
        .at_container(px(896.0), |look| {
            look.flex()
                .shadow_css(&[BoxShadow::new(px(-1.0), px(0.0), theme().border)])
        })
}

fn shown_when(is_shown: bool) -> Look {
    if is_shown {
        return Look::new().flex();
    }
    Look::new().hidden()
}

fn inert_of(is_inert: bool) -> Option<bool> {
    is_inert.then_some(true)
}

fn doom_title_of(doomed: Option<Doomed>) -> &'static str {
    match doomed {
        Some(Doomed::Trash) => "Empty the trash?",
        _ => "Delete this note for good?",
    }
}

fn doom_action_of(doomed: Option<Doomed>) -> &'static str {
    match doomed {
        Some(Doomed::Trash) => "Empty trash",
        _ => "Delete note",
    }
}

fn press_shortcut(store: Store, key: &str) -> bool {
    match key {
        "n" => write_note(store),
        "j" => act(store, |notebook| notebook.step(true)),
        "k" => act(store, |notebook| notebook.step(false)),
        "/" => focus_later("[data-note-search]".to_string(), Caret::Kept),
        _ => return false,
    }
    true
}

struct DoomDialog {
    key: Key,
    store: Store,
}

component!(DoomDialog);

impl DoomDialog {
    #[track_caller]
    pub fn new(store: Store) -> Self {
        Self {
            key: Key::here(),
            store,
        }
    }
}

impl RenderOnce for DoomDialog {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self { store, .. } = self;

        let doomed = store.read().doomed;
        AlertDialog::new()
            .open(doomed.is_some())
            .on_open_change({
                let store = store.clone();
                move |is_open: bool| {
                    if !is_open {
                        act(store, |notebook| notebook.doomed = None);
                    }
                }
            })
            .child(
                AlertDialogContent::new()
                    .child(
                        AlertDialogHeader::new()
                            .child(AlertDialogTitle::new().child(doom_title_of(doomed)))
                            .child(
                                AlertDialogDescription::new()
                                    .child(
                                        "This cannot be undone. Restore a note first if you may need it again.",
                                    ),
                            ),
                    )
                    .child(
                        AlertDialogFooter::new()
                            .child(AlertDialogCancel::new().child("Keep it"))
                            .child(
                                AlertDialogAction::new()
                                    .variant(ButtonVariant::Destructive)
                                    .on_click(move |_| act(
                                        store,
                                        |notebook| notebook.delete_doomed(),
                                    ))
                                    .child(doom_action_of(doomed)),
                            ),
                    ),
            )
    }
}

pub struct App02 {
    key: Key,
}

component!(App02);
ndekoui_gpui::default_new!(App02);

#[allow(dead_code)]
impl App02 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for App02 {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let store: Store = use_signal(window, cx, first_notebook);
        let narrow = use_is_narrow(window, cx, SHEETS_BELOW_REM);
        let is_narrow = narrow.is_narrow();
        let is_nav_shown = is_narrow && store.read().is_nav_open;
        let is_reading = store.read().is_reading;
        let message = store.read().message.clone();

        let press = {
            let store = store.clone();
            move |event: KeyDownEvent| {
                let is_asking = store.peek().doomed.is_some();
                let is_ignored = is_asking || has_command(&event);
                if is_ignored {
                    return;
                }
                let is_in_trash = store.peek().view == View::Trash;
                let key = html::key_of(&event).to_string();
                let is_blocked = is_in_trash && key == "n";
                if is_blocked {
                    return;
                }
                if press_shortcut(store, &key) {
                    prevent_default();
                }
            }
        };
        let open_nav = {
            let store = store.clone();
            move |()| {
                act(store, |notebook| notebook.is_nav_open = true);
                focus_later("[data-sheet-close=\"folders\"]".to_string(), Caret::Kept);
            }
        };
        let close_nav = {
            let store = store.clone();
            move |()| {
                act(store, |notebook| notebook.is_nav_open = false);
                focus_later("[data-sheet-open=\"folders\"]".to_string(), Caret::Kept);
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
                            .inert(inert_of(is_nav_shown).is_some())
                            .child(
                                div()
                                    .look(
                                        Look::new()
                                            .bg(theme().sidebar)
                                            .hidden()
                                            .w(rems(13.0))
                                            .flex_shrink_0()
                                            .p_3()
                                            .at_container(px(896.0), |look| look.flex()),
                                    )
                                    .role(Role::Complementary)
                                    .aria_label("Folders and tags")
                                    .child(Folders::new(store)),
                            )
                            .child(
                                div()
                                    .look(cn([list_look(), shown_when(!is_reading)]))
                                    .role(Role::Region)
                                    .aria_label("Notes")
                                    .child(NoteList::new(store).on_open_nav(open_nav)),
                            )
                            .child(
                                div()
                                    .look(cn([reader_look(), shown_when(is_reading)]))
                                    .role(Role::Main)
                                    .children(Editor::new(store).roots(window, cx)),
                            ),
                    )
                    .child(
                        InlineSheet::new()
                            .look(Look::new().at_container(px(896.0), |look| look.hidden()))
                            .name("folders")
                            .label("Folders and tags")
                            .close_label("Close folders and tags")
                            .side(InlineSheetSide::Start)
                            .is_open(is_nav_shown)
                            .panel_look(Look::new().bg(theme().sidebar).gap_1().p_3())
                            .on_close(close_nav)
                            .when(is_narrow, |parent| parent.child(Folders::new(store))),
                    )
                    .child(LiveRegion::new().message(message)),
            )
            .child(DoomDialog::new(store))
            .child(narrow.probe())
    }
}
