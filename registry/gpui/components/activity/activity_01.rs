use gpui::Role;
use ndekoui_gpui::html;
use ndekoui_gpui::prelude::*;

use crate::components::ui::animated_size::{AnimatedSize, AnimatedSizeAs, SizeAxis};

use super::parts::activity_model::{
    ActivityEvent, EventBody, TASK_HISTORY, TASK_KEY, change_of, kind_of,
};
use super::parts::event_parts::{ActorName, ChangeDetail, EventGlyph, sentence_of};
use super::parts::motion_parts::Swap;
use super::parts::time::{count_label, exact_time_of, relative_time_of};

fn time_button_look() -> Look {
    Look::new()
        .text_color(theme().muted_foreground)
        .flex_shrink_0()
        .cursor_pointer()
        .rounded(theme().radius_sm)
        .text_xs()
        .line_height(rems(1.0))
        .whitespace_nowrap()
        .tabular()
        .transition(Moves::COLORS, 150, Curve::Default)
        .hover(|look| look.text_color(theme().foreground))
        .focus_visible(|look| look.ring(px(3.0), theme().ring.opacity(0.25)))
}

fn is_history_event(event: &ActivityEvent) -> bool {
    let is_comment = matches!(event.body, EventBody::Comment(_));
    !is_comment
}

fn history_events() -> Vec<ActivityEvent> {
    let mut events = TASK_HISTORY.to_vec();
    events.retain(is_history_event);
    events
}

fn time_label_of(at: &str, is_exact: bool) -> String {
    if is_exact {
        return exact_time_of(at);
    }
    relative_time_of(at)
}

fn time_aria_label_of(label: &str) -> String {
    format!("{label}. Switch between the exact and the relative time")
}

struct EventTime {
    key: Key,
    at: &'static str,
}

component!(EventTime);

impl EventTime {
    #[track_caller]
    pub fn new() -> Self {
        Self {
            key: Key::here(),
            at: "",
        }
    }

    pub fn at(mut self, at: &'static str) -> Self {
        self.at = at;
        self
    }
}

impl RenderOnce for EventTime {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self { at, .. } = self;

        let is_exact = use_signal(window, cx, || false);
        let exact = is_exact();
        let label = time_label_of(at, exact);
        let aria_label = time_aria_label_of(&label);
        html::button()
            .look(time_button_look())
            .aria_pressed(exact)
            .aria_label(aria_label)
            .on_click(move |_| is_exact.set(!exact))
            .child(
                AnimatedSize::new()
                    .r#as(AnimatedSizeAs::Span)
                    .axis(SizeAxis::Width)
                    .child(
                        Swap::new()
                            .swap_key(label.clone())
                            .content(move || div().child(label.clone())),
                    ),
            )
    }
}

struct HistoryEntry {
    key: Key,
    event: ActivityEvent,
}

component!(HistoryEntry);

impl HistoryEntry {
    #[track_caller]
    pub fn new(event: ActivityEvent) -> Self {
        Self {
            key: Key::here(),
            event,
        }
    }
}

impl RenderOnce for HistoryEntry {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self { event, .. } = self;

        let detail = change_of(&event);
        div()
            .look(Look::new().flex().gap_3().py_2())
            .child(EventGlyph::new(kind_of(&event)))
            .child(
                div()
                    .look(Look::new().min_w_0().flex_1().pt_0p5())
                    .child(
                        div()
                            .look(Look::new().flex().items_start().justify_between().gap_3())
                            .child(
                                html::inline()
                                    .look(
                                        Look::new()
                                            .text_color(theme().muted_foreground)
                                            .min_w_0()
                                            .text_size(px(13.0))
                                            .line_height(rems(1.25)),
                                    )
                                    .child(ActorName::new().actor_id(event.actor_id))
                                    .child(" ")
                                    .child(sentence_of(&event)),
                            )
                            .child(EventTime::new().at(event.at)),
                    )
                    .when_some(detail, |parent, change| {
                        parent.child(ChangeDetail::new(change).look(Look::new().mt_1()))
                    }),
            )
    }
}

pub struct Activity01 {
    key: Key,
}

component!(Activity01);
ndekoui_gpui::default_new!(Activity01);

#[allow(dead_code)]
impl Activity01 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for Activity01 {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let events = history_events();
        let count = count_label(events.len(), "change", "changes");
        div()
            .look(Look::new().w_full().max_w(rems(28.0)))
            .role(Role::Region)
            .aria_label("Task history")
            .child(
                div()
                    .look(
                        Look::new()
                            .flex()
                            .items_baseline()
                            .justify_between()
                            .gap_3(),
                    )
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .text_sm()
                                    .line_height(rems(1.25))
                                    .font_weight(FontWeight::MEDIUM),
                            )
                            .child("History"),
                    )
                    .child(
                        html::inline()
                            .look(
                                Look::new()
                                    .text_color(theme().muted_foreground)
                                    .text_xs()
                                    .line_height(rems(1.0)),
                            )
                            .child(div().look(Look::new().tabular()).child(TASK_KEY))
                            .child(format!(" · {count}")),
                    ),
            )
            .child(
                div().look(Look::new().mt_2()).role(Role::List).children(
                    events
                        .into_iter()
                        .map(|event| HistoryEntry::new(event).key(event.id)),
                ),
            )
    }
}
