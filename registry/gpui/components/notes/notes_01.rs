use gpui::{KeyDownEvent, Role};
use ndekoui_gpui::control::prevent_default;
use ndekoui_gpui::html;
use ndekoui_gpui::html::WebKey;
use ndekoui_gpui::icons::{ArrowLeftIcon, SearchIcon, StickyNoteIcon};
use ndekoui_gpui::prelude::*;

use crate::components::lib::words::count_of;
use crate::components::ui::badge::{Badge, BadgeVariant};
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::components::ui::input::Input;
use crate::components::ui::live_region::LiveRegion;

use super::parts::library::{
    NOTES, Note, card_look, enter_look, has_text, in_one_paragraph, stepped,
};
use super::parts::marked_text::MarkedText;

fn shell_look() -> Look {
    Look::new()
        .w_full()
        .max_w(rems(48.0))
        .overflow_hidden()
        .sm(|look| {
            look.grid()
                .h(rems(26.0))
                .grid_columns(&[Track::Rem(17.0), Track::Fr(1.0)])
        })
}

fn row_look() -> Look {
    Look::new()
        .flex()
        .w_full()
        .cursor_pointer()
        .flex_col()
        .gap_0p5()
        .rounded(theme().radius_md)
        .px_2p5()
        .py_2()
        .text_left()
        .transition(Moves::COLORS, 150, Curve::Default)
        .hover(|look| look.bg(theme().foreground.opacity(0.04)))
        .focus_visible(|look| look.ring(px(3.0), theme().ring.opacity(0.25)))
        .when_data("selected", |look| look.bg(theme().foreground.opacity(0.06)))
}

fn list_pane_look() -> Look {
    Look::new()
        .flex()
        .min_h_0()
        .flex_col()
        .gap_2()
        .p_2()
        .when_data("covered", |look| look.hidden())
        .sm(|look| {
            look.bg(theme().foreground.opacity(0.02))
                .when_data("covered", |look| look.flex())
        })
}

fn read_pane_look() -> Look {
    Look::new()
        .flex()
        .min_h_0()
        .flex_col()
        .overflow_y_scroll()
        .p_5()
        .when_data("closed", |look| look.hidden())
        .sm(|look| look.when_data("closed", |look| look.flex()))
}

fn found_notes(query: &str) -> Vec<&'static Note> {
    NOTES.iter().filter(|note| has_text(note, query)).collect()
}

fn shown_note(found: &[&'static Note], selected: &str) -> Option<&'static Note> {
    let kept = found.iter().find(|note| note.id == selected);
    kept.or(found.first()).copied()
}

fn stepped_id(found: &[&'static Note], selected: &str, is_down: bool) -> Option<&'static str> {
    let shown = shown_note(found, selected)?;
    let index = found.iter().position(|note| note.id == shown.id)?;
    let next = stepped(index, found.len(), is_down);
    found.get(next).map(|note| note.id)
}

fn result_text_of(query: &str, count: usize) -> String {
    if query.trim().is_empty() {
        return String::new();
    }
    let counted = count_of(count, "note", None);
    format!("{counted} found")
}

struct NoteRow {
    key: Key,
    note: Note,
    query: String,
    is_selected: bool,
    on_open: EventHandler<()>,
}

component!(NoteRow);

impl NoteRow {
    #[track_caller]
    pub fn new(note: Note) -> Self {
        Self {
            key: Key::here(),
            note,
            query: String::new(),
            is_selected: false,
            on_open: Callback::new(|_| {}),
        }
    }

    pub fn query(mut self, query: impl Into<String>) -> Self {
        self.query = query.into();
        self
    }

    pub fn is_selected(mut self, is_selected: bool) -> Self {
        self.is_selected = is_selected;
        self
    }

    pub fn on_open(mut self, on_open: impl Fn(()) + 'static) -> Self {
        self.on_open = Callback::new(on_open);
        self
    }
}

impl RenderOnce for NoteRow {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self {
            note,
            query,
            is_selected,
            on_open,
            ..
        } = self;

        html::button()
            .look(row_look())
            .data("selected", is_selected)
            .data("selected=true", is_selected)
            .when(is_selected, |parent| parent.aria_current("true"))
            .on_click(move |_| on_open.call(()))
            .child(
                div()
                    .look(
                        Look::new()
                            .w_full()
                            .truncate()
                            .text_size(px(13.0))
                            .font_weight(FontWeight::MEDIUM),
                    )
                    .child(MarkedText::new().text(note.title).query(query.clone())),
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
                    .child(
                        MarkedText::new()
                            .text(in_one_paragraph(note.body))
                            .query(query),
                    ),
            )
            .child(
                div()
                    .look(
                        Look::new()
                            .text_color(theme().muted_foreground)
                            .mt_0p5()
                            .text_size(px(11.0))
                            .tabular(),
                    )
                    .child(note.edited),
            )
    }
}

struct NotePage {
    key: Key,
    note: Note,
    query: String,
}

component!(NotePage);

impl NotePage {
    #[track_caller]
    pub fn new(note: Note) -> Self {
        Self {
            key: Key::here(),
            note,
            query: String::new(),
        }
    }

    pub fn query(mut self, query: impl Into<String>) -> Self {
        self.query = query.into();
        self
    }
}

impl RenderOnce for NotePage {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self { note, query, .. } = self;

        div()
            .look(cn([enter_look(), Look::new().flex().flex_col().gap_3()]))
            .child(
                div()
                    .look(
                        Look::new()
                            .text_color(theme().muted_foreground)
                            .text_xs()
                            .line_height(rems(1.0)),
                    )
                    .child(format!("Edited {}", note.edited)),
            )
            .child(
                div()
                    .look(
                        Look::new()
                            .text_lg()
                            .line_height(rems(1.75))
                            .font_weight(FontWeight::SEMIBOLD)
                            .balance(),
                    )
                    .child(MarkedText::new().text(note.title).query(query.clone())),
            )
            .child(
                div()
                    .look(Look::new().flex().flex_wrap().gap_1p5())
                    .children(note.tags.iter().map(|tag| {
                        Badge::new()
                            .key(*tag)
                            .variant(BadgeVariant::Secondary)
                            .child(*tag)
                    })),
            )
            .child(
                div()
                    .look(
                        Look::new()
                            .text_sm()
                            .line_height(rems(1.5))
                            .whitespace_normal(),
                    )
                    .child(MarkedText::new().text(note.body).query(query)),
            )
    }
}

pub struct Notes01 {
    key: Key,
}

component!(Notes01);
ndekoui_gpui::default_new!(Notes01);

#[allow(dead_code)]
impl Notes01 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for Notes01 {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let query = use_signal(window, cx, String::new);
        let selected = use_signal(window, cx, || NOTES[0].id);
        let is_reading = use_signal(window, cx, || false);
        let found = found_notes(&query.read());
        let shown = shown_note(&found, selected());
        let shown_id = shown.map(|note| note.id);
        let result_text = result_text_of(&query.read(), found.len());
        let press_key = {
            let is_reading = is_reading.clone();
            let query = query.clone();
            let selected = selected.clone();
            move |event: KeyDownEvent| {
                let key = html::key_of(&event);
                if key == WebKey::Escape {
                    query.set(String::new());
                    return;
                }
                if key == WebKey::Enter {
                    is_reading.set(true);
                    return;
                }
                let is_down = key == WebKey::ArrowDown;
                let is_arrow = is_down || key == WebKey::ArrowUp;
                if !is_arrow {
                    return;
                }
                prevent_default();
                let found = found_notes(&query.peek());
                let next = stepped_id(&found, *selected.peek(), is_down);
                if let Some(next) = next {
                    selected.set(next);
                }
            }
        };
        div()
            .look(cn([card_look(), shell_look()]))
            .role(Role::Region)
            .aria_label("Notes")
            .child(
                div()
                    .look(list_pane_look())
                    .data("covered", is_reading())
                    .child(
                        div()
                            .look(Look::new().relative())
                            .child(
                                SearchIcon::new().look(
                                    Look::new()
                                        .text_color(theme().muted_foreground)
                                        .pointer_events_none()
                                        .absolute()
                                        .top_1_2()
                                        .left_2p5()
                                        .size_3p5()
                                        .translate_y(relative(-0.5)),
                                ),
                            )
                            .child(
                                Input::new()
                                    .look(Look::new().pl_8())
                                    .r#type("search")
                                    .placeholder("Search notes")
                                    .aria_label("Search notes")
                                    .value(query())
                                    .on_value_change({
                                        let query = query.clone();
                                        move |text: String| query.set(text)
                                    })
                                    .on_key_down(press_key),
                            ),
                    )
                    .child(LiveRegion::new().message(result_text))
                    .when(found.is_empty(), |parent| {
                        parent.child(
                            div()
                                .look(
                                    Look::new()
                                        .flex()
                                        .flex_1()
                                        .flex_col()
                                        .items_center()
                                        .justify_center()
                                        .gap_3()
                                        .px_4()
                                        .py_10()
                                        .text_center(),
                                )
                                .child(
                                    div()
                                        .look(
                                            Look::new()
                                                .text_color(theme().muted_foreground)
                                                .text_size(px(13.0)),
                                        )
                                        .child("No note mentions this. Try a shorter word."),
                                )
                                .child(
                                    Button::new()
                                        .variant(ButtonVariant::Outline)
                                        .size(ButtonSize::Sm)
                                        .on_click({
                                            let query = query.clone();
                                            move |_| query.set(String::new())
                                        })
                                        .child("Clear the search"),
                                ),
                        )
                    })
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .flex()
                                    .min_h_0()
                                    .flex_col()
                                    .gap_0p5()
                                    .overflow_y_scroll(),
                            )
                            .role(Role::List)
                            .children(found.iter().copied().map(|note| {
                                div().id(note.id).child(
                                    NoteRow::new(*note)
                                        .query(query())
                                        .is_selected(shown_id == Some(note.id))
                                        .on_open({
                                            let is_reading = is_reading.clone();
                                            let selected = selected.clone();
                                            move |_| {
                                                selected.set(note.id);
                                                is_reading.set(true);
                                            }
                                        }),
                                )
                            })),
                    ),
            )
            .child(
                div()
                    .look(read_pane_look())
                    .data("closed", !is_reading())
                    .child(
                        Button::new()
                            .look(
                                Look::new()
                                    .mb_3()
                                    .ml_neg_2()
                                    .w_fit()
                                    .sm(|look| look.hidden()),
                            )
                            .variant(ButtonVariant::Ghost)
                            .size(ButtonSize::Sm)
                            .on_click(move |_| is_reading.set(false))
                            .child(ArrowLeftIcon::new())
                            .child("All notes"),
                    )
                    .children(
                        shown
                            .into_iter()
                            .map(|note| NotePage::new(*note).key(note.id).query(query())),
                    )
                    .when(shown.is_none(), |parent| {
                        parent.child(
                            div()
                                .look(
                                    Look::new()
                                        .text_color(theme().muted_foreground)
                                        .m_auto()
                                        .flex()
                                        .flex_col()
                                        .items_center()
                                        .gap_2()
                                        .text_size(px(13.0)),
                                )
                                .child(StickyNoteIcon::new().look(Look::new().size_5()))
                                .child("Nothing to preview"),
                        )
                    }),
            )
    }
}
