use gpui::ClickEvent;
use ndekoui_gpui::html;
use ndekoui_gpui::prelude::*;

use super::calendar_time::{Moment, is_past};
use super::types::CalendarEvent;
use super::utils::{event_chip_style, flag_of, time_label_on_day};

fn row_look() -> Look {
    Look::new()
        .flex()
        .w_full()
        .cursor_pointer()
        .items_start()
        .gap_3()
        .rounded(theme().radius_md)
        .px_2()
        .py_2()
        .text_left()
        .text_size(px(13.0))
        .transition(Moves::COLORS, 150, Curve::Default)
        .hover(|look| look.bg(theme().foreground.opacity(0.04)))
        .focus_visible(|look| look.ring(px(3.0), theme().ring.opacity(0.25)))
        .when_data("past-event", |look| look.opacity(0.6))
}

pub struct EventListRow {
    key: Key,
    event: CalendarEvent,
    day: Moment,
    on_click: EventHandler<ClickEvent>,
    look: Look,
}

component!(EventListRow);

#[allow(dead_code)]
impl EventListRow {
    #[track_caller]
    pub fn new(event: CalendarEvent) -> Self {
        Self {
            key: Key::here(),
            event,
            day: 0,
            on_click: Callback::new(|_| {}),
            look: Look::new(),
        }
    }

    pub fn day(mut self, day: Moment) -> Self {
        self.day = day;
        self
    }

    pub fn on_click(mut self, on_click: impl Fn(ClickEvent) + 'static) -> Self {
        self.on_click = Callback::new(on_click);
        self
    }

    pub fn look(mut self, look: Look) -> Self {
        self.look = look;
        self
    }
}

impl RenderOnce for EventListRow {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self {
            event,
            day,
            on_click,
            look,
            ..
        } = self;

        let looks = cn([row_look(), look]);
        let style = event_chip_style(event.color);
        let past = flag_of(is_past(event.end));
        let when = time_label_on_day(&event, day);
        let has_location = !event.location.is_empty();
        html::button()
            .look(cn([looks, style]))
            .data("past-event", past.is_some())
            .on_click(move |click| on_click.call(click))
            .child(
                div()
                    .look(
                        Look::new()
                            .mt(px(5.0))
                            .size_2()
                            .flex_shrink_0()
                            .rounded_full()
                            .using(|look, vars| look.bg(vars.color("chip"))),
                    )
                    .data("aria-hidden", true),
            )
            .child(
                div()
                    .look(
                        Look::new()
                            .text_color(theme().muted_foreground)
                            .w_20()
                            .flex_shrink_0()
                            .tabular()
                            .at_container(px(672.0), |look| look.w_32()),
                    )
                    .child(when),
            )
            .child(
                div()
                    .look(Look::new().flex().min_w_0().flex_1().flex_col().gap_0p5())
                    .child(
                        div()
                            .look(Look::new().truncate().font_weight(FontWeight::MEDIUM))
                            .child(event.title.clone()),
                    )
                    .when(has_location, |parent| {
                        parent.child(
                            div()
                                .look(
                                    Look::new()
                                        .text_color(theme().muted_foreground)
                                        .truncate()
                                        .text_xs()
                                        .line_height(rems(1.0)),
                                )
                                .child(event.location.clone()),
                        )
                    }),
            )
    }
}
