use gpui::{KeyDownEvent, Role};
use ndekoui_gpui::html;
use ndekoui_gpui::html::WebKey;
use ndekoui_gpui::icons::{AudioLinesIcon, MicIcon, SearchIcon};
use ndekoui_gpui::prelude::*;

use crate::components::lib::words::count_of;
use crate::components::ui::button::Button;
use crate::components::ui::input::Input;

use super::dom::{focus_later, hold_typing};
use super::model::{Meeting, Phase, clock_of};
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
        .px_2p5()
        .py_2()
        .text_left()
        .transition(Moves::COLORS, 150, Curve::Default)
        .focus_visible(|look| look.ring(px(3.0), theme().ring.opacity(0.25)))
}

fn row_tone_of(is_open: bool) -> Look {
    if is_open {
        return Look::new().bg(theme().foreground.opacity(0.07));
    }
    Look::new().hover(|look| look.bg(theme().foreground.opacity(0.04)))
}

fn status_of(meeting: &Meeting) -> String {
    if !meeting.is_finished {
        return "Not finished".to_string();
    }
    let left = meeting.open_actions();
    if left == 0 {
        return "All done".to_string();
    }
    let actions = count_of(left, "action", None);
    format!("{actions} left")
}

fn show_meeting(store: Store, id: u32) {
    act(store, |recorder| recorder.show(id));
    focus_later("[data-sheet-open=\"meetings\"]");
}

fn start_recording(store: Store) {
    act(store, |recorder| recorder.start());
    focus_later("[aria-label=\"Mark this moment\"]");
}

struct MeetingRow {
    key: Key,
    store: Store,
    meeting: Meeting,
}

component!(MeetingRow);

impl MeetingRow {
    #[track_caller]
    pub fn new(store: Store, meeting: Meeting) -> Self {
        Self {
            key: Key::here(),
            store,
            meeting,
        }
    }
}

impl RenderOnce for MeetingRow {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self { store, meeting, .. } = self;

        let id = meeting.id;
        let is_open = store.read().open == id;
        div().child(
            html::button()
                .look(cn([row_look(), row_tone_of(is_open)]))
                .when(is_open, |parent| parent.aria_current("page"))
                .on_click(move |_| show_meeting(store, id))
                .child(
                    div()
                        .look(Look::new().flex().min_w_0().items_center().gap_2())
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
                                .child(meeting.title.clone()),
                        )
                        .when(!meeting.is_finished, |parent| {
                            parent.child(
                                div()
                                    .look(
                                        Look::new()
                                            .bg(theme().destructive)
                                            .size_1p5()
                                            .flex_shrink_0()
                                            .rounded_full(),
                                    )
                                    .data("aria-hidden", true),
                            )
                        }),
                )
                .child(
                    div()
                        .look(
                            Look::new()
                                .text_color(theme().muted_foreground)
                                .flex()
                                .min_w_0()
                                .items_center()
                                .justify_between()
                                .gap_2()
                                .text_xs()
                                .line_height(rems(1.0))
                                .tabular(),
                        )
                        .child(div().look(Look::new().truncate()).child(format!(
                            "{}, {}",
                            meeting.when,
                            clock_of(meeting.heard)
                        )))
                        .child(
                            div()
                                .look(Look::new().flex_shrink_0())
                                .child(status_of(&meeting)),
                        ),
                ),
        )
    }
}

pub struct Meetings {
    key: Key,
    store: Store,
}

component!(Meetings);

#[allow(dead_code)]
impl Meetings {
    #[track_caller]
    pub fn new(store: Store) -> Self {
        Self {
            key: Key::here(),
            store,
        }
    }
}

impl RenderOnce for Meetings {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self { store, .. } = self;

        let recorder = store.read();
        let query = recorder.query.clone();
        let listed: Vec<Meeting> = recorder
            .listed()
            .iter()
            .filter_map(|id| recorder.meeting_of(*id).cloned())
            .collect();
        let is_busy = recorder.phase != Phase::Idle;
        let press = {
            let store = store.clone();
            move |event: KeyDownEvent| {
                hold_typing(&event);
                if html::key_of(&event) == WebKey::Escape {
                    act(store, |recorder| recorder.query = String::new());
                }
            }
        };
        div()
            .look(
                Look::new()
                    .flex()
                    .min_h_0()
                    .w_full()
                    .flex_1()
                    .flex_col()
                    .gap_3(),
            )
            .child(
                div()
                    .look(
                        Look::new()
                            .flex()
                            .h_8()
                            .flex_shrink_0()
                            .items_center()
                            .gap_2()
                            .px_2(),
                    )
                    .child(
                        AudioLinesIcon::new().look(
                            Look::new()
                                .text_color(theme().primary_ink)
                                .size(rems(1.125)),
                        ),
                    )
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .text_sm()
                                    .line_height(rems(1.25))
                                    .font_weight(FontWeight::SEMIBOLD),
                            )
                            .child("Earshot"),
                    ),
            )
            .child(
                Button::new()
                    .look(Look::new().w_full())
                    .disabled(is_busy)
                    .on_click({
                        let store = store.clone();
                        move |_| start_recording(store)
                    })
                    .child(MicIcon::new())
                    .child("Record a meeting"),
            )
            .when(is_busy, |parent| {
                parent.child(
                    div()
                        .look(
                            Look::new()
                                .text_color(theme().muted_foreground)
                                .px_2()
                                .text_xs()
                                .line_height(rems(1.0)),
                        )
                        .child("Finish the current recording to start another."),
                )
            })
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
                            .aria_label("Search meetings")
                            .placeholder("Search meetings")
                            .value(query)
                            .on_value_change({
                                let store = store.clone();
                                move |text: String| act(store, |recorder| recorder.query = text)
                            })
                            .on_key_down(press),
                    ),
            )
            .child(
                div()
                    .look(Look::new().min_h_0().flex_1().overflow_y_scroll())
                    .role(Role::Navigation)
                    .aria_label("Meetings")
                    .when(listed.is_empty(), |parent| {
                        parent.child(
                            div()
                                .look(
                                    Look::new()
                                        .text_color(theme().muted_foreground)
                                        .px_2()
                                        .py_6()
                                        .text_center()
                                        .text_size(px(13.0)),
                                )
                                .child("No meeting has this name."),
                        )
                    })
                    .child(
                        div()
                            .look(Look::new().flex().flex_col().gap_px())
                            .role(Role::List)
                            .children(listed.into_iter().map(|meeting| {
                                MeetingRow::new(store, meeting.clone()).key(meeting.id.to_string())
                            })),
                    ),
            )
    }
}
