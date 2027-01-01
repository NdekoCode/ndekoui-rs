use gpui::Role;
use ndekoui_gpui::html;
use ndekoui_gpui::html::ScrollEvent;
use ndekoui_gpui::icons::{PinIcon, PinOffIcon};
use ndekoui_gpui::prelude::*;

use crate::components::ui::label::Label;
use crate::components::ui::switch::Switch;

use super::parts::cells::{grid_card_look, hint_look, toolbar_look};

const WEEKS: usize = 12;

const FIRST_WIDTH: usize = 144;

const WEEK_WIDTH: usize = 84;

const FULL: u32 = 100;

#[derive(Clone)]
struct Depot {
    name: &'static str,
    loads: [u32; WEEKS],
}

const DEPOTS: [Depot; 6] = [
    Depot {
        name: "Harbor Row",
        loads: [62, 70, 74, 81, 88, 96, 104, 98, 90, 84, 72, 66],
    },
    Depot {
        name: "Mill Bridge",
        loads: [48, 52, 57, 60, 66, 71, 77, 80, 76, 70, 61, 55],
    },
    Depot {
        name: "Pinecrest",
        loads: [83, 86, 91, 97, 103, 109, 106, 99, 94, 89, 85, 80],
    },
    Depot {
        name: "Quarry Lane",
        loads: [35, 38, 44, 47, 52, 58, 63, 61, 54, 49, 42, 37],
    },
    Depot {
        name: "Saltmarsh",
        loads: [71, 69, 73, 78, 82, 87, 92, 101, 97, 88, 79, 74],
    },
    Depot {
        name: "Windmill Yard",
        loads: [55, 59, 64, 68, 70, 75, 79, 83, 78, 72, 65, 60],
    },
];

fn head_cell_look() -> Look {
    Look::new()
        .bg(theme().card)
        .text_color(theme().muted_foreground)
        .hairline_b()
        .border_color(theme().border)
        .h_10()
        .px_2()
        .text_xs()
        .line_height(rems(1.0))
        .font_weight(FontWeight::MEDIUM)
        .whitespace_nowrap()
}

fn body_cell_look() -> Look {
    Look::new()
        .hairline_b()
        .border_color(theme().border)
        .h_10()
        .px_1()
        .text_size(px(13.0))
}

fn stuck_look() -> Look {
    Look::new().bg(theme().card).sticky().z(10)
}

fn left_edge_look() -> Look {
    Look::new()
        .after(|look| {
            look.bg(theme().border)
                .absolute()
                .top_0()
                .bottom_0()
                .right_0()
                .w(theme().hairline)
                .opacity(0.0)
                .transition(Moves::OPACITY, 150, Curve::Default)
        })
        .when_data("lifted", |look| look.after(|look| look.opacity(1.0)))
}

fn right_edge_look() -> Look {
    Look::new().before(|look| {
        look.bg(theme().border)
            .absolute()
            .top_0()
            .bottom_0()
            .left_0()
            .w(theme().hairline)
    })
}

fn pin_look() -> Look {
    Look::new()
        .mx_auto()
        .flex()
        .h_7()
        .cursor_pointer()
        .items_center()
        .gap_1()
        .rounded(theme().radius_md)
        .px_1p5()
        .tabular()
        .transition(Moves::COLORS, 150, Curve::Default)
        .hover(|look| {
            look.text_color(theme().foreground)
                .bg(theme().foreground.opacity(0.05))
        })
        .focus_visible(|look| look.ring(px(3.0), theme().ring.opacity(0.4)))
        .when_data("aria-pressed", |look| look.text_color(theme().primary_ink))
        .svg_look(|look| look.size_3().opacity(0.6))
}

fn load_look() -> Look {
    Look::new()
        .flex()
        .h_8()
        .items_center()
        .justify_center()
        .rounded(theme().radius_md)
        .tabular()
        .transition(Moves::COLORS, 150, Curve::Default)
}

fn week_label(week: usize) -> String {
    format!("Week {}", week + 1)
}

fn ordered_weeks(pinned: Option<usize>) -> Vec<usize> {
    let others = (0..WEEKS).filter(|week| Some(*week) != pinned);
    let mut weeks: Vec<usize> = pinned.into_iter().collect();
    weeks.extend(others);
    weeks
}

fn average_of(loads: &[u32]) -> u32 {
    let total: u32 = loads.iter().sum();
    total / loads.len() as u32
}

fn load_style_of(load: u32) -> Option<Look> {
    if load > FULL {
        return None;
    }
    let share = load / 5;
    let style = Look::new().bg(theme().primary.opacity(share as f32 / 100.0));
    Some(style)
}

fn load_look_of(load: u32) -> Look {
    if load > FULL {
        return cn([
            load_look(),
            Look::new()
                .bg(theme().warning.opacity(0.15))
                .text_color(theme().warning_foreground)
                .font_weight(FontWeight::MEDIUM),
        ]);
    }
    load_look()
}

fn pinned_look_of(is_pinned: bool) -> Look {
    if is_pinned {
        return Look::new().bg(theme().card).sticky().z(10).after(|look| {
            look.bg(theme().border)
                .absolute()
                .top_0()
                .bottom_0()
                .right_0()
                .w(theme().hairline)
        });
    }
    Look::new()
}

fn pinned_style_of(is_pinned: bool) -> Look {
    if is_pinned {
        return Look::new()
            .left(px(FIRST_WIDTH as f32))
            .w(px(WEEK_WIDTH as f32));
    }
    Look::new().w(px(WEEK_WIDTH as f32))
}

fn first_style() -> Look {
    Look::new().left_0().w(px(FIRST_WIDTH as f32))
}

fn table_style() -> Look {
    let weeks_width = WEEKS * WEEK_WIDTH;
    let total = FIRST_WIDTH + weeks_width + WEEK_WIDTH;
    Look::new().w(px(total as f32))
}

fn total_look_of(is_kept: bool) -> Look {
    if is_kept {
        return Look::new().sticky().right_0().z(10);
    }
    Look::new().relative()
}

fn present_if(is_present: bool) -> Option<&'static str> {
    is_present.then_some("")
}

fn crowded_weeks() -> usize {
    let loads = DEPOTS.iter().flat_map(|depot| depot.loads.iter());
    loads.filter(|load| **load > FULL).count()
}

fn pin_glyph(is_pinned: bool) -> AnyElement {
    if is_pinned {
        return PinOffIcon::new().into_any_element();
    }
    PinIcon::new().into_any_element()
}

fn week_head(week: usize, pinned: Signal<Option<usize>>) -> AnyElement {
    let is_pinned = pinned() == Some(week);
    let toggle = {
        let is_pinned = is_pinned.clone();
        let week = week.clone();
        move |_| {
            let next = (!is_pinned).then_some(week);
            pinned.set(next);
        }
    };
    html::table_cell()
        .key(week)
        .look(cn([
            pinned_style_of(is_pinned),
            cn([head_cell_look(), pinned_look_of(is_pinned)]),
        ]))
        .child(
            html::button()
                .look(pin_look())
                .aria_pressed(is_pinned)
                .aria_label(format!("Pin {} beside the depots", week_label(week)))
                .on_click(toggle)
                .child(format!("W{}", week + 1))
                .child(pin_glyph(is_pinned)),
        )
        .into_any_element()
}

fn load_cell(load: u32, week: usize, is_pinned: bool) -> AnyElement {
    html::table_cell()
        .key(week)
        .look(cn([
            pinned_style_of(is_pinned),
            cn([body_cell_look(), pinned_look_of(is_pinned)]),
        ]))
        .child(
            div()
                .look(cn([
                    load_look_of(load),
                    load_style_of(load).unwrap_or_default(),
                ]))
                .child(format!("{load}%")),
        )
        .into_any_element()
}

fn depot_row(
    depot: &'static Depot,
    pinned: Option<usize>,
    is_scrolled: bool,
    is_kept: bool,
) -> AnyElement {
    let weeks = ordered_weeks(pinned);
    html::table_row()
        .key(depot.name)
        .child(
            html::table_cell()
                .look(cn([
                    first_style(),
                    cn([
                        body_cell_look(),
                        stuck_look(),
                        left_edge_look(),
                        Look::new()
                            .px_3()
                            .text_left()
                            .font_weight(FontWeight::MEDIUM),
                    ]),
                ]))
                .data("lifted", present_if(is_scrolled).is_some())
                .child(depot.name),
        )
        .children(
            weeks
                .into_iter()
                .map(|week| load_cell(depot.loads[week], week, pinned == Some(week))),
        )
        .child(
            html::table_cell()
                .look(cn([
                    body_cell_look(),
                    Look::new()
                        .bg(theme().card)
                        .text_center()
                        .font_weight(FontWeight::MEDIUM)
                        .tabular(),
                    right_edge_look(),
                    total_look_of(is_kept),
                ]))
                .child(format!("{}%", average_of(&depot.loads))),
        )
        .into_any_element()
}

pub struct DataGrid02 {
    key: Key,
}

component!(DataGrid02);
ndekoui_gpui::default_new!(DataGrid02);

#[allow(dead_code)]
impl DataGrid02 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for DataGrid02 {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let pinned = use_signal(window, cx, || None::<usize>);
        let is_scrolled = use_signal(window, cx, || false);
        let is_kept = use_signal(window, cx, || true);
        let weeks = ordered_weeks(pinned());
        let follow_scroll = {
            let is_scrolled = is_scrolled.clone();
            move |event: ScrollEvent| {
                let is_now = event.scroll_left() > 0.0;
                if is_now != *is_scrolled.peek() {
                    is_scrolled.set(is_now);
                }
            }
        };
        div()
            .look(cn([grid_card_look(), Look::new().max_w(rems(48.0))]))
            .role(Role::Region)
            .aria_label("Depot load by week")
            .child(
                div()
                    .look(toolbar_look())
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .text_sm()
                                    .line_height(rems(1.25))
                                    .font_weight(FontWeight::MEDIUM),
                            )
                            .child("Depot load"),
                    )
                    .child(div().look(hint_look()).child(format!(
                        "Illustrative, {} weeks over capacity",
                        crowded_weeks()
                    )))
                    .child(
                        Label::new()
                            .look(
                                Look::new()
                                    .ml_auto()
                                    .text_xs()
                                    .line_height(rems(1.0))
                                    .font_weight(FontWeight::NORMAL),
                            )
                            .child(Switch::new().checked(is_kept()).on_checked_change({
                                let is_kept = is_kept.clone();
                                move |next| is_kept.set(next)
                            }))
                            .child("Keep the average in view"),
                    ),
            )
            .child(
                html::tag()
                    .look(
                        Look::new()
                            .hairline_t()
                            .border_color(theme().border)
                            .overflow_x_scroll(),
                    )
                    .tabindex(0)
                    .role(Role::Region)
                    .aria_label("Weeks, scrolls sideways")
                    .on_scroll(follow_scroll)
                    .child(
                        html::table()
                            .data("table-fixed", true)
                            .look(cn([Look::new(), table_style()]))
                            .child(
                                html::table_part().child(
                                    html::table_row()
                                        .child(
                                            html::table_cell()
                                                .look(cn([
                                                    first_style(),
                                                    cn([
                                                        head_cell_look(),
                                                        stuck_look(),
                                                        left_edge_look(),
                                                        Look::new().px_3().text_left(),
                                                    ]),
                                                ]))
                                                .data("lifted", present_if(is_scrolled()).is_some())
                                                .data(
                                                    "lifted=true",
                                                    present_if(is_scrolled()).is_some(),
                                                )
                                                .child("Depot"),
                                        )
                                        .children(
                                            weeks.into_iter().map(|week| week_head(week, pinned)),
                                        )
                                        .child(
                                            html::table_cell()
                                                .look(cn([
                                                    Look::new().w(px(WEEK_WIDTH as f32)),
                                                    cn([
                                                        head_cell_look(),
                                                        right_edge_look(),
                                                        total_look_of(is_kept()),
                                                        Look::new().text_center(),
                                                    ]),
                                                ]))
                                                .child("Average"),
                                        ),
                                ),
                            )
                            .child(
                                html::table_part()
                                    .look(Look::new().descendants("tr", |look| {
                                        look.last(|look| {
                                            look.children_look(|look| look.border_b_0())
                                        })
                                    }))
                                    .children(DEPOTS.iter().map(|depot| {
                                        depot_row(depot, pinned(), is_scrolled(), is_kept())
                                    })),
                            ),
                    ),
            )
    }
}
