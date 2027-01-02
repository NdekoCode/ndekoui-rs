use gpui::Role;
use ndekoui_gpui::html;
use ndekoui_gpui::prelude::*;

use super::data::WorkEvent;
use super::work_glyphs::EventGlyph;
use super::work_model::{actor_name_of, clock_of, event_days_of};

struct EventRow {
    key: Key,
    event: WorkEvent,
}

component!(EventRow);

impl EventRow {
    #[track_caller]
    pub fn new(event: WorkEvent) -> Self {
        Self {
            key: Key::here(),
            event,
        }
    }
}

impl RenderOnce for EventRow {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self { event, .. } = self;

        let name = actor_name_of(event.actor_id);
        let clock = clock_of(event.at);
        div()
            .look(Look::new().flex().gap_3().py_1p5())
            .child(EventGlyph::new(event.kind))
            .child(
                html::inline()
                    .look(
                        Look::new()
                            .text_color(theme().muted_foreground)
                            .min_w_0()
                            .flex_1()
                            .pt_0p5()
                            .text_size(px(13.0))
                            .line_height(rems(1.25)),
                    )
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .text_color(theme().foreground)
                                    .font_weight(FontWeight::MEDIUM),
                            )
                            .child(name),
                    )
                    .child(format!(" {}", event.text))
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .ml_2()
                                    .text_xs()
                                    .line_height(rems(1.0))
                                    .tabular(),
                            )
                            .child(clock),
                    ),
            )
    }
}

pub struct ActivityPanel {
    key: Key,
    events: Vec<WorkEvent>,
}

component!(ActivityPanel);

#[allow(dead_code)]
impl ActivityPanel {
    #[track_caller]
    pub fn new(events: Vec<WorkEvent>) -> Self {
        Self {
            key: Key::here(),
            events,
        }
    }
}

impl RenderOnce for ActivityPanel {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self { events, .. } = self;

        let days = event_days_of(&events);
        div()
            .look(Look::new().flex().flex_col().gap_2())
            .children(days.into_iter().map(|day| {
                div()
                    .id(day.key.clone())
                    .look(Look::new())
                    .role(Role::Region)
                    .aria_label(day.label.clone())
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .text_color(theme().muted_foreground)
                                    .pb_1()
                                    .text_xs()
                                    .line_height(rems(1.0))
                                    .font_weight(FontWeight::MEDIUM),
                            )
                            .child(day.label.clone()),
                    )
                    .child(
                        div().look(Look::new()).role(Role::List).children(
                            day.events
                                .into_iter()
                                .map(|event| EventRow::new(event.clone()).key(event.id.clone())),
                        ),
                    )
            }))
    }
}
