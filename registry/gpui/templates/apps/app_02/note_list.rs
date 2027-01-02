use gpui::{KeyDownEvent, Role};
use ndekoui_gpui::html;
use ndekoui_gpui::html::WebKey;
use ndekoui_gpui::icons::{ListChecksIcon, MenuIcon, PenIcon, PinIcon, SearchIcon};
use ndekoui_gpui::prelude::*;

use crate::components::lib::words::count_of;
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::components::ui::input::Input;

use super::dom::{Caret, focus_later, hold_typing};
use super::model::{Doomed, Note, View, progress_of, snippet_of, title_of};
use super::store::{Store, act};

fn row_look() -> Look {
    Look::new()
        .flex()
        .w_full()
        .min_w_0()
        .cursor_pointer()
        .flex_col()
        .gap_0p5()
        .rounded(theme().radius_lg)
        .px_3()
        .py_2p5()
        .text_left()
        .transition(Moves::COLORS, 150, Curve::Default)
        .focus_visible(|look| look.ring(px(3.0), theme().ring.opacity(0.25)))
}

fn row_tone_of(is_open: bool) -> Look {
    if is_open {
        return Look::new().bg(theme().primary.opacity(0.1));
    }
    Look::new().hover(|look| look.bg(theme().foreground.opacity(0.04)))
}

fn empty_words_of(view: &View, is_searching: bool) -> (&'static str, &'static str) {
    if is_searching {
        return ("No note matches", "Try another word, or clear the search.");
    }
    match view {
        View::Trash => (
            "The trash is empty",
            "Deleted notes wait here until you clear them.",
        ),
        View::Tag(_) => ("No note has this tag", "Add it from the top of a note."),
        View::Folder(_) => (
            "This folder is empty",
            "Write the first note, or move one here.",
        ),
        View::All => ("No notes yet", "Write the first one."),
    }
}

fn read_note(store: Store, id: u32) {
    act(store, |notebook| notebook.read(id));
    focus_later("[aria-label=\"Back to the list\"]".to_string(), Caret::Kept);
}

pub fn write_note(store: Store) {
    act(store, |notebook| notebook.create());
    focus_later("[data-note-title]".to_string(), Caret::Kept);
}

struct NoteRow {
    key: Key,
    store: Store,
    note: Note,
    is_open: bool,
    query: String,
}

component!(NoteRow);

impl NoteRow {
    #[track_caller]
    pub fn new(store: Store, note: Note) -> Self {
        Self {
            key: Key::here(),
            store,
            note,
            is_open: false,
            query: String::new(),
        }
    }

    pub fn is_open(mut self, is_open: bool) -> Self {
        self.is_open = is_open;
        self
    }

    pub fn query(mut self, query: impl Into<String>) -> Self {
        self.query = query.into();
        self
    }
}

impl RenderOnce for NoteRow {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self {
            store,
            note,
            is_open,
            query,
            ..
        } = self;

        let id = note.id;
        let progress = progress_of(&note);
        let snippet = snippet_of(&note, &query);
        div().child(
            html::button()
                .look(cn([row_look(), row_tone_of(is_open)]))
                .when(is_open, |parent| parent.aria_current("true"))
                .on_click(move |_| read_note(store, id))
                .child(
                    div()
                        .look(Look::new().flex().min_w_0().items_center().gap_1p5())
                        .child(
                            div()
                                .look(
                                    Look::new()
                                        .min_w_0()
                                        .flex_1()
                                        .truncate()
                                        .text_size(px(13.0))
                                        .font_weight(FontWeight::MEDIUM),
                                )
                                .child(title_of(&note)),
                        )
                        .when(note.is_pinned, |parent| {
                            parent
                                .child(
                                    PinIcon::new().look(
                                        Look::new()
                                            .text_color(theme().primary_ink)
                                            .size_3p5()
                                            .flex_shrink_0(),
                                    ),
                                )
                                .child(div().look(Look::new().sr_only()).child("Pinned"))
                        }),
                )
                .child(
                    div()
                        .look(
                            Look::new()
                                .text_color(theme().muted_foreground)
                                .line_clamp(2)
                                .text_xs()
                                .line_height(rems(1.0)),
                        )
                        .child(snippet),
                )
                .child(
                    div()
                        .look(
                            Look::new()
                                .text_color(theme().muted_foreground)
                                .flex()
                                .items_center()
                                .gap_2()
                                .pt_0p5()
                                .text_xs()
                                .line_height(rems(1.0))
                                .tabular(),
                        )
                        .child(div().child(note.edited.clone()))
                        .when_some(progress, |parent, (done, all)| {
                            parent.child(
                                div()
                                    .look(Look::new().flex().items_center().gap_1())
                                    .child(ListChecksIcon::new().look(Look::new().size_3()))
                                    .child(format!("{done} of {all} done")),
                            )
                        }),
                ),
        )
    }
}

struct EmptyList {
    key: Key,
    store: Store,
    is_searching: bool,
}

component!(EmptyList);

impl EmptyList {
    #[track_caller]
    pub fn new(store: Store) -> Self {
        Self {
            key: Key::here(),
            store,
            is_searching: false,
        }
    }

    pub fn is_searching(mut self, is_searching: bool) -> Self {
        self.is_searching = is_searching;
        self
    }
}

impl RenderOnce for EmptyList {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self {
            store,
            is_searching,
            ..
        } = self;

        let view = store.read().view.clone();
        let is_trash = view == View::Trash;
        let (title, line) = empty_words_of(&view, is_searching);
        div()
            .look(
                Look::new()
                    .flex()
                    .flex_col()
                    .items_center()
                    .gap_1()
                    .px_6()
                    .py_16()
                    .text_center(),
            )
            .child(
                div()
                    .look(
                        Look::new()
                            .text_sm()
                            .line_height(rems(1.25))
                            .font_weight(FontWeight::MEDIUM),
                    )
                    .child(title),
            )
            .child(
                div()
                    .look(
                        Look::new()
                            .text_color(theme().muted_foreground)
                            .text_size(px(13.0))
                            .balance(),
                    )
                    .child(line),
            )
            .map(|parent| {
                if is_searching {
                    return parent.child(
                        Button::new()
                            .look(Look::new().mt_3())
                            .variant(ButtonVariant::Outline)
                            .size(ButtonSize::Sm)
                            .on_click(move |_| {
                                act(store, |notebook| notebook.query = String::new())
                            })
                            .child("Clear search"),
                    );
                }
                if !is_trash {
                    return parent.child(
                        Button::new()
                            .look(Look::new().mt_3())
                            .variant(ButtonVariant::Outline)
                            .size(ButtonSize::Sm)
                            .on_click(move |_| write_note(store))
                            .child("Write a note"),
                    );
                }
                parent
            })
    }
}

pub struct NoteList {
    key: Key,
    store: Store,
    on_open_nav: EventHandler<()>,
}

component!(NoteList);

#[allow(dead_code)]
impl NoteList {
    #[track_caller]
    pub fn new(store: Store) -> Self {
        Self {
            key: Key::here(),
            store,
            on_open_nav: Callback::new(|_| {}),
        }
    }

    pub fn on_open_nav(mut self, on_open_nav: impl Fn(()) + 'static) -> Self {
        self.on_open_nav = Callback::new(on_open_nav);
        self
    }
}

impl RenderOnce for NoteList {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self {
            store, on_open_nav, ..
        } = self;

        let notebook = store.read();
        let listed = notebook.listed();
        let query = notebook.query.clone();
        let is_searching = !query.trim().is_empty();
        let is_trash = notebook.view == View::Trash;
        let count = listed.len();
        let notes: Vec<Note> = listed
            .iter()
            .filter_map(|id| notebook.note(*id).cloned())
            .collect();
        let press = {
            let store = store.clone();
            move |event: KeyDownEvent| {
                hold_typing(&event);
                if html::key_of(&event) == WebKey::Escape {
                    act(store, |notebook| notebook.query = String::new());
                }
            }
        };
        div()
            .look(Look::new().flex().min_h_0().w_full().flex_1().flex_col())
            .child(
                div()
                    .look(
                        Look::new()
                            .flex()
                            .flex_shrink_0()
                            .flex_col()
                            .gap_2()
                            .p_3()
                            .pb_2(),
                    )
                    .child(
                        div()
                            .look(Look::new().flex().h_9().items_center().gap_1p5())
                            .child(
                                Button::new()
                                    .look(Look::new().at_container(px(896.0), |look| look.hidden()))
                                    .variant(ButtonVariant::Ghost)
                                    .size(ButtonSize::Icon)
                                    .aria_label("Open folders and tags")
                                    .data("sheet-open=folders", true)
                                    .on_click(move |_| on_open_nav.call(()))
                                    .child(MenuIcon::new()),
                            )
                            .child(
                                div()
                                    .look(Look::new().min_w_0().flex_1().pl_1())
                                    .child(
                                        div()
                                            .look(
                                                Look::new()
                                                    .truncate()
                                                    .text_sm()
                                                    .line_height(rems(1.25))
                                                    .font_weight(FontWeight::SEMIBOLD),
                                            )
                                            .child(notebook.view_name()),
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
                                            .child(count_of(count, "note", None)),
                                    ),
                            )
                            .map(|parent| {
                                if is_trash {
                                    return parent.child(
                                        Button::new()
                                            .variant(ButtonVariant::Ghost)
                                            .size(ButtonSize::Sm)
                                            .disabled(notebook.count_in(&View::Trash) == 0)
                                            .on_click(move |_| {
                                                act(store, |notebook| {
                                                    notebook.doomed = Some(Doomed::Trash)
                                                })
                                            })
                                            .child("Empty trash"),
                                    );
                                }
                                parent.child(
                                    Button::new()
                                        .variant(ButtonVariant::Ghost)
                                        .size(ButtonSize::Icon)
                                        .aria_label("New note")
                                        .on_click({
                                            let store = store.clone();
                                            move |_| write_note(store)
                                        })
                                        .child(PenIcon::new()),
                                )
                            }),
                    )
                    .child(
                        div()
                            .look(Look::new().relative())
                            .role(Role::Search)
                            .child(
                                SearchIcon::new().look(
                                    Look::new()
                                        .text_color(theme().muted_foreground)
                                        .pointer_events_none()
                                        .absolute()
                                        .top_1_2()
                                        .left_2p5()
                                        .size_4()
                                        .translate_y(relative(-0.5)),
                                ),
                            )
                            .child(
                                Input::new()
                                    .look(Look::new().pl_8())
                                    .r#type("search")
                                    .data("note-search", true)
                                    .aria_label("Search in these notes")
                                    .placeholder("Search in these notes")
                                    .value(query.clone())
                                    .on_value_change({
                                        let store = store.clone();
                                        move |text: String| {
                                            act(store, |notebook| notebook.query = text)
                                        }
                                    })
                                    .on_key_down(press),
                            ),
                    ),
            )
            .when(notes.is_empty(), |parent| {
                parent.child(EmptyList::new(store).is_searching(is_searching))
            })
            .child(
                div()
                    .look(
                        Look::new()
                            .flex()
                            .min_h_0()
                            .flex_1()
                            .flex_col()
                            .gap_px()
                            .overflow_y_scroll()
                            .px_2()
                            .pb_3(),
                    )
                    .role(Role::List)
                    .children(notes.into_iter().map(|note| {
                        NoteRow::new(store, note.clone())
                            .key(note.id.to_string())
                            .is_open(notebook.open == Some(note.id))
                            .query(query.clone())
                    })),
            )
    }
}
