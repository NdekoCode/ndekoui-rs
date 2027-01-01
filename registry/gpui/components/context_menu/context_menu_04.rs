use gpui::Role;
use ndekoui_gpui::html;
use ndekoui_gpui::prelude::*;

use crate::components::ui::context_menu::{
    ContextMenu, ContextMenuContent, ContextMenuGroup, ContextMenuGroupLabel, ContextMenuItem,
    ContextMenuRadioGroup, ContextMenuRadioItem, ContextMenuSeparator, ContextMenuTrigger,
};

fn card_look() -> Look {
    Look::new()
        .bg(theme().card)
        .ring(theme().hairline, theme().border)
        .flex()
        .w_full()
        .min_w_0()
        .max_w(rems(28.0))
        .flex_col()
        .gap_3()
        .rounded(theme().radius_xl)
        .p_4()
        .shadow_css(&[BoxShadow::new(px(0.0), px(1.0), black().opacity(0.04)).blur_radius(px(2.0))])
}

fn cell_look() -> Look {
    Look::new()
        .flex()
        .h(rems(3.5))
        .w_full()
        .cursor_default()
        .flex_col()
        .items_start()
        .justify_between()
        .rounded(theme().radius_md)
        .p_1p5()
        .text_left()
        .text_xs()
        .line_height(rems(1.0))
        .transition(Moves::COLORS, 150, Curve::Default)
        .select_none()
        .focus_visible(|look| look.ring(px(3.0), theme().ring.opacity(0.25)))
}

const WEEKDAYS: [&str; 7] = ["Mon", "Tue", "Wed", "Thu", "Fri", "Sat", "Sun"];

const NOTHING: &str = "none";

#[derive(Clone, Copy, Debug)]
struct Shift {
    value: &'static str,
    label: &'static str,
    short: &'static str,
    hours: u32,
    tone: fn() -> Look,
}

const SHIFTS: [Shift; 3] = [
    Shift {
        value: "early",
        label: "Early, 7 am to 3 pm",
        short: "Early",
        hours: 8,
        tone: || Look::new().bg(theme().info.opacity(0.15)),
    },
    Shift {
        value: "late",
        label: "Late, 3 pm to 9 pm",
        short: "Late",
        hours: 6,
        tone: || Look::new().bg(theme().warning.opacity(0.15)),
    },
    Shift {
        value: "off",
        label: "Day off",
        short: "Off",
        hours: 0,
        tone: || Look::new().bg(theme().success.opacity(0.1)),
    },
];

fn first_week() -> Vec<&'static str> {
    vec![
        "early", "early", "late", NOTHING, "early", "off", "off", "late", "late", "early", "early",
        NOTHING, "off", "off",
    ]
}

fn shift_of(value: &str) -> Option<Shift> {
    SHIFTS.into_iter().find(|shift| shift.value == value)
}

fn known_value_of(value: &str) -> &'static str {
    shift_of(value).map(|shift| shift.value).unwrap_or(NOTHING)
}

fn hours_of(days: &[&'static str]) -> u32 {
    let shifts = days.iter().filter_map(|day| shift_of(day));
    shifts.map(|shift| shift.hours).sum()
}

fn open_text_of(days: &[&'static str]) -> String {
    let open = days.iter().filter(|day| **day == NOTHING).count();
    match open {
        0 => "Every day is planned".to_string(),
        1 => "1 day left to plan".to_string(),
        _ => format!("{open} days left to plan"),
    }
}

fn day_name_of(index: usize) -> String {
    let weekday = WEEKDAYS[index % WEEKDAYS.len()];
    let number = index + 5;
    format!("{weekday} {number}")
}

fn tone_of(value: &str) -> Look {
    let Some(shift) = shift_of(value) else {
        return Look::new()
            .hairline_border()
            .border_dashed()
            .border_color(theme().foreground.opacity(0.2));
    };
    (shift.tone)()
}

fn short_of(value: &str) -> &'static str {
    shift_of(value).map(|shift| shift.short).unwrap_or("Open")
}

struct DayCell {
    key: Key,
    index: usize,
    value: &'static str,
    on_plan: EventHandler<&'static str>,
    on_repeat: EventHandler<()>,
}

component!(DayCell);

impl DayCell {
    #[track_caller]
    pub fn new() -> Self {
        Self {
            key: Key::here(),
            index: 0,
            value: "",
            on_plan: Callback::new(|_| {}),
            on_repeat: Callback::new(|_| {}),
        }
    }

    pub fn index(mut self, index: usize) -> Self {
        self.index = index;
        self
    }

    pub fn value(mut self, value: &'static str) -> Self {
        self.value = value;
        self
    }

    pub fn on_plan(mut self, on_plan: impl Fn(&'static str) + 'static) -> Self {
        self.on_plan = Callback::new(on_plan);
        self
    }

    pub fn on_repeat(mut self, on_repeat: impl Fn(()) + 'static) -> Self {
        self.on_repeat = Callback::new(on_repeat);
        self
    }
}

impl RenderOnce for DayCell {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self {
            index,
            value,
            on_plan,
            on_repeat,
            ..
        } = self;

        let name = day_name_of(index);
        let short = short_of(value);
        let is_open = value == NOTHING;
        div().child(
            ContextMenu::new()
                .child(
                    ContextMenuTrigger::new().child(
                        html::button()
                            .look(cn([cell_look(), tone_of(value)]))
                            .aria_label(format!("{name}, {short}"))
                            .child(
                                div()
                                    .look(
                                        Look::new().text_color(theme().muted_foreground).tabular(),
                                    )
                                    .child((index + 5).to_string()),
                            )
                            .child(
                                div()
                                    .look(
                                        Look::new()
                                            .max_w_full()
                                            .truncate()
                                            .font_weight(FontWeight::MEDIUM),
                                    )
                                    .child(short),
                            ),
                    ),
                )
                .child(
                    ContextMenuContent::new()
                        .look(Look::new().min_w(rems(13.0)))
                        .label(format!("Plan {name}"))
                        .child(
                            ContextMenuGroup::new()
                                .child(ContextMenuGroupLabel::new().child(name))
                                .child(
                                    ContextMenuRadioGroup::new()
                                        .value(value)
                                        .on_value_change({
                                            let on_plan = on_plan.clone();
                                            move |next: String| on_plan.call(known_value_of(&next))
                                        })
                                        .children(SHIFTS.into_iter().map(|shift| {
                                            ContextMenuRadioItem::new()
                                                .key(shift.value)
                                                .value(shift.value)
                                                .close_on_click(true)
                                                .child(shift.label)
                                        })),
                                ),
                        )
                        .child(ContextMenuSeparator::new())
                        .child(
                            ContextMenuItem::new()
                                .disabled(is_open)
                                .on_click(move |_| on_repeat.call(()))
                                .child("Repeat to the end of the week"),
                        )
                        .child(
                            ContextMenuItem::new()
                                .disabled(is_open)
                                .on_click(move |_| on_plan.call(NOTHING))
                                .child("Clear the day"),
                        ),
                ),
        )
    }
}

pub struct ContextMenu04 {
    key: Key,
}

component!(ContextMenu04);
ndekoui_gpui::default_new!(ContextMenu04);

#[allow(dead_code)]
impl ContextMenu04 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for ContextMenu04 {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let days = use_signal(window, cx, first_week);
        let repeat = {
            let days = days.clone();
            move |index: usize| {
                let mut listed = days.write();
                let value = listed[index];
                let week_end = (index / WEEKDAYS.len() + 1) * WEEKDAYS.len();
                listed[index..week_end].fill(value);
            }
        };
        let hours = hours_of(&days.read());
        let open_text = open_text_of(&days.read());
        div()
            .look(card_look())
            .role(Role::Region)
            .aria_label("Shift planner")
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
                            .child("Naledi's shifts, October"),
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
                            .child(format!("{hours} hours")),
                    ),
            )
            .child(
                div()
                    .look(
                        Look::new()
                            .text_color(theme().muted_foreground)
                            .grid()
                            .grid_cols(7)
                            .gap_1()
                            .px_1p5()
                            .text_size(px(11.0)),
                    )
                    .data("aria-hidden", true)
                    .children(
                        WEEKDAYS
                            .into_iter()
                            .map(|weekday| div().id(weekday).child(weekday)),
                    ),
            )
            .child(
                div()
                    .look(Look::new().grid().grid_cols(7).gap_1())
                    .role(Role::List)
                    .children(days.cloned().into_iter().enumerate().map(|(index, value)| {
                        DayCell::new()
                            .key(index)
                            .index(index)
                            .value(value)
                            .on_plan({
                                let days = days.clone();
                                let index = index.clone();
                                move |next: &'static str| days.write()[index] = next
                            })
                            .on_repeat({
                                let repeat = repeat.clone();
                                move |_| repeat(index)
                            })
                    })),
            )
            .child(
                div()
                    .look(
                        Look::new()
                            .text_color(theme().muted_foreground)
                            .flex()
                            .flex_wrap()
                            .justify_between()
                            .gap_x_4()
                            .gap_y_1()
                            .text_xs()
                            .line_height(rems(1.0)),
                    )
                    .child(div().child("Right press or hold a day to plan it."))
                    .child(div().child(open_text)),
            )
    }
}
