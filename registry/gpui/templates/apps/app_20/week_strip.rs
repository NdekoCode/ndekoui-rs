use gpui::Role;
use ndekoui_gpui::prelude::*;
use ndekoui_gpui::{html, paint};

use super::model::{Day, Journal};

fn day_look() -> Look {
    Look::new()
        .flex()
        .min_w_0()
        .flex_1()
        .cursor_pointer()
        .flex_col()
        .items_center()
        .gap_1p5()
        .rounded(theme().radius_lg)
        .px_1()
        .py_2()
        .text_xs()
        .line_height(rems(1.0))
        .transition(Moves::COLORS, 150, Curve::Default)
        .focus_visible(|look| look.ring(px(3.0), theme().ring.opacity(0.25)))
        .at_container(px(768.0), |look| look.max_w_20())
}

fn arc_look() -> Look {
    Look::new()
        .stroke(theme().primary)
        .fill_none()
        .transition(Moves::SIZE, 300, Curve::OutStrong)
        .motion_reduce(|look| look.no_transition())
}

fn day_look_of(is_selected: bool) -> Look {
    if is_selected {
        return Look::new()
            .bg(theme().foreground.opacity(0.07))
            .font_weight(FontWeight::MEDIUM);
    }
    Look::new()
        .text_color(theme().muted_foreground)
        .hover(|look| look.bg(theme().foreground.opacity(0.03)))
}

fn arc_style_of(met: usize, total: usize) -> Look {
    let left = 1.0 - met as f64 / total as f64;
    Look::new().stroke_dash(&[1.0]).stroke_offset(left as f32)
}

fn arc_look_of(met: usize) -> Look {
    if met == 0 {
        return Look::new().opacity(0.0);
    }
    Look::new()
}

struct StripDay {
    key: Key,
    index: usize,
    day: Day,
    journal: Signal<Journal>,
}

component!(StripDay);

impl StripDay {
    #[track_caller]
    pub fn new(day: Day, journal: Signal<Journal>) -> Self {
        Self {
            key: Key::here(),
            index: 0,
            day,
            journal,
        }
    }

    pub fn index(mut self, index: usize) -> Self {
        self.index = index;
        self
    }
}

impl RenderOnce for StripDay {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self {
            index,
            day,
            journal,
            ..
        } = self;

        let journal = journal;
        let is_selected = journal.read().selected == index;
        let met = journal.read().met_count(index);
        let total = journal.read().habits.len();
        let short = &day.name[..3];
        html::button()
            .look(cn([day_look(), day_look_of(is_selected)]))
            .aria_pressed(is_selected)
            .aria_label(format!(
                "{} {} March, {met} of {total} habits",
                day.name, day.date
            ))
            .on_click(move |_| journal.write().select(index))
            .child(div().child(short.to_string()))
            .child(
                div()
                    .look(
                        Look::new()
                            .relative()
                            .flex()
                            .size_9()
                            .items_center()
                            .justify_center(),
                    )
                    .child(
                        paint::vector(36.0, 36.0)
                            .look(Look::new().absolute().inset_0().size_full().rotate(-90.0))
                            .data("aria-hidden", true)
                            .shape(
                                paint::circle(18.0, 18.0, 16.0).look(cn([
                                    Look::new().stroke_width(px(3.0)),
                                    Look::new()
                                        .stroke(theme().foreground.opacity(0.1))
                                        .fill_none(),
                                ])),
                            )
                            .shape(
                                paint::circle(18.0, 18.0, 16.0)
                                    .look(cn([
                                        Look::new().stroke_width(px(3.0)),
                                        cn([arc_look(), arc_look_of(met)]),
                                        arc_style_of(met, total),
                                    ]))
                                    .attribute("pathLength", "1")
                                    .attribute("stroke-linecap", "round"),
                            ),
                    )
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .text_color(theme().foreground)
                                    .text_size(px(13.0))
                                    .tabular(),
                            )
                            .child(day.date.to_string()),
                    ),
            )
    }
}

pub struct WeekStrip {
    key: Key,
    journal: Signal<Journal>,
}

component!(WeekStrip);

#[allow(dead_code)]
impl WeekStrip {
    #[track_caller]
    pub fn new(journal: Signal<Journal>) -> Self {
        Self {
            key: Key::here(),
            journal,
        }
    }
}

impl RenderOnce for WeekStrip {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self { journal, .. } = self;

        let week = journal.read().week();
        div()
            .look(
                Look::new()
                    .flex()
                    .flex_shrink_0()
                    .justify_between()
                    .gap_0p5()
                    .at_container(px(768.0), |look| look.justify_start().gap_2()),
            )
            .role(Role::Group)
            .aria_label("Last 7 days")
            .children(
                week.into_iter()
                    .map(|(index, day)| StripDay::new(day, journal).key(index).index(index)),
            )
    }
}
