use gpui::{FocusHandle, Role};
use ndekoui_gpui::control::prevent_default;
use ndekoui_gpui::html::ScrollEvent;
use ndekoui_gpui::icons::{ArrowDownIcon, ArrowUpIcon};
use ndekoui_gpui::page::{PixelsVector2D, ScrollBehavior};
use ndekoui_gpui::prelude::*;
use ndekoui_gpui::text_field::FormEvent;
use ndekoui_gpui::{control, html, page};

use crate::components::ui::badge::{Badge, BadgeVariant};
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::components::ui::input::Input;

use super::parts::cells::{grid_card_look, hint_look, toolbar_look};
use super::parts::orders::grouped_digits;

const TOTAL: usize = 10_000;

const ROW_HEIGHT: f64 = 36.0;

const VIEW_HEIGHT: f64 = 360.0;

const SPARE_ROWS: usize = 6;

fn grid_look() -> Look {
    Look::new()
        .grid()
        .grid_columns(&[
            Track::Rem(4.5),
            Track::AtLeast(8.0, 1.0),
            Track::Rem(7.0),
            Track::Rem(6.0),
            Track::Rem(5.5),
        ])
        .items_center()
        .gap_3()
        .px_3()
        .min_w(rems(36.0))
}

fn line_look() -> Look {
    Look::new()
        .hairline_b()
        .border_color(theme().border)
        .absolute()
        .left_0()
        .right_0()
        .text_size(px(13.0))
        .transition(Moves::COLORS, 150, Curve::Default)
        .hover(|look| look.bg(theme().foreground.opacity(0.025)))
        .when_data("marked", |look| look.bg(theme().primary.opacity(0.08)))
}

const PLACES: [&str; 5] = [
    "Harbor Row",
    "Mill Bridge",
    "Pinecrest",
    "Saltmarsh",
    "Windmill Yard",
];

const KINDS: [&str; 4] = ["Received", "Moved", "Counted", "Sent"];

#[derive(Clone, Copy, Debug, PartialEq)]
struct Movement {
    number: usize,
    place: &'static str,
    kind: usize,
    units: usize,
    minutes: usize,
}

fn movement_at(index: usize) -> Movement {
    let mixed = index * 7919 + 104_729;
    Movement {
        number: index + 1,
        place: PLACES[mixed % PLACES.len()],
        kind: mixed / 11 % KINDS.len(),
        units: mixed / 13 % 240 + 1,
        minutes: mixed / 17 % 1440,
    }
}

fn kind_variant_of(kind: usize) -> BadgeVariant {
    match kind {
        0 => BadgeVariant::Success,
        1 => BadgeVariant::Info,
        2 => BadgeVariant::Secondary,
        _ => BadgeVariant::Outline,
    }
}

fn clock_of(minutes: usize) -> String {
    let hours = minutes / 60;
    let rest = minutes % 60;
    format!("{hours:02}:{rest:02}")
}

fn first_row_at(scroll_top: f64) -> usize {
    let row = (scroll_top / ROW_HEIGHT).floor().max(0.0) as usize;
    row.min(TOTAL - 1)
}

fn rows_in_view() -> usize {
    (VIEW_HEIGHT / ROW_HEIGHT).ceil() as usize
}

fn window_of(first: usize) -> std::ops::Range<usize> {
    let start = first.saturating_sub(SPARE_ROWS);
    let end = first + rows_in_view() + SPARE_ROWS;
    start..end.min(TOTAL)
}

fn place_text_of(first: usize) -> String {
    let last = first + rows_in_view();
    let from = grouped_digits(first as u32 + 1);
    let to = grouped_digits(last.min(TOTAL) as u32);
    let total = grouped_digits(TOTAL as u32);
    format!("{from} to {to} of {total}")
}

fn drawn_text_of(first: usize) -> String {
    let count = window_of(first).len();
    format!("{count} rows in the page")
}

fn row_style_of(index: usize) -> Look {
    let top = index as f64 * ROW_HEIGHT;
    Look::new().top(px(top as f32)).h(px(ROW_HEIGHT as f32))
}

fn body_style() -> Look {
    let height = TOTAL as f64 * ROW_HEIGHT;
    Look::new().h(px(height as f32))
}

fn top_of(index: usize) -> f64 {
    index as f64 * ROW_HEIGHT
}

fn wanted_row_of(text: &str) -> Option<usize> {
    let digits: String = text.chars().filter(char::is_ascii_digit).collect();
    let number = digits.parse::<usize>().ok()?;
    let is_known = (1..=TOTAL).contains(&number);
    is_known.then(|| number - 1)
}

fn is_wrong_row(text: &str) -> bool {
    let is_empty = text.trim().is_empty();
    !is_empty && wanted_row_of(text).is_none()
}

fn present_if(is_present: bool) -> Option<&'static str> {
    is_present.then_some("")
}

fn row_view(index: usize, marked: Option<usize>) -> AnyElement {
    let movement = movement_at(index);
    div()
        .id(index)
        .look(cn([row_style_of(index), cn([grid_look(), line_look()])]))
        .role(Role::Row)
        .aria_row_index(index + 2)
        .data("marked", present_if(marked == Some(index)).is_some())
        .child(
            div()
                .look(Look::new().text_color(theme().muted_foreground).tabular())
                .role(Role::Cell)
                .child(grouped_digits(movement.number as u32)),
        )
        .child(
            div()
                .look(Look::new().truncate().font_weight(FontWeight::MEDIUM))
                .role(Role::Cell)
                .child(movement.place),
        )
        .child(
            div().look(Look::new()).role(Role::Cell).child(
                Badge::new()
                    .variant(kind_variant_of(movement.kind))
                    .child(KINDS[movement.kind]),
            ),
        )
        .child(
            div()
                .look(Look::new().text_right().tabular())
                .role(Role::Cell)
                .child(movement.units.to_string()),
        )
        .child(
            div()
                .look(
                    Look::new()
                        .text_color(theme().muted_foreground)
                        .text_right()
                        .tabular(),
                )
                .role(Role::Cell)
                .child(clock_of(movement.minutes)),
        )
        .into_any_element()
}

pub struct DataGrid08 {
    key: Key,
}

component!(DataGrid08);
ndekoui_gpui::default_new!(DataGrid08);

#[allow(dead_code)]
impl DataGrid08 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for DataGrid08 {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let first = use_signal(window, cx, || 0_usize);
        let wanted = use_signal(window, cx, String::new);
        let marked = use_signal(window, cx, || None::<usize>);
        let frame = use_signal(window, cx, || None::<FocusHandle>);
        let go_to = {
            let frame = frame.clone();
            move |index: usize| {
                let mounted = frame.peek().clone();
                spawn(async move {
                    if let Some(mounted) = mounted {
                        let target = PixelsVector2D::new(0.0, top_of(index));
                        let _ = page::scroll_node(&mounted, target, ScrollBehavior::Instant);
                    }
                });
            }
        };
        let follow_scroll = {
            let first = first.clone();
            move |event: ScrollEvent| {
                let next = first_row_at(event.scroll_top());
                if next != *first.peek() {
                    first.set(next);
                }
            }
        };
        let submit = {
            let go_to = go_to.clone();
            let marked = marked.clone();
            let wanted = wanted.clone();
            move |_: FormEvent| {
                prevent_default();
                let Some(index) = wanted_row_of(&wanted.peek()) else {
                    return;
                };
                marked.set(Some(index));
                go_to(index);
            }
        };
        let is_wrong = is_wrong_row(&wanted.read());
        div()
            .look(cn([grid_card_look(), Look::new().max_w(rems(48.0))]))
            .role(Role::Region)
            .aria_label("Stock movements")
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
                            .child("Movements"),
                    )
                    .child(
                        div()
                            .look(cn([hint_look(), Look::new().tabular()]))
                            .child(place_text_of(first())),
                    )
                    .child(control::form(
                        submit,
                        div()
                            .look(Look::new().ml_auto().flex().items_center().gap_1())
                            .child(
                                Input::new()
                                    .look(
                                        Look::new()
                                            .h_7()
                                            .w(rems(7.0))
                                            .text_xs()
                                            .line_height(rems(1.0))
                                            .md(|look| look.text_xs().line_height(rems(1.0))),
                                    )
                                    .placeholder("Go to row")
                                    .aria_label("Row number, from 1 to 10,000")
                                    .aria_invalid(is_wrong)
                                    .value(wanted())
                                    .on_value_change(move |next| wanted.set(next)),
                            )
                            .child(
                                Button::new()
                                    .r#type("button")
                                    .variant(ButtonVariant::Ghost)
                                    .size(ButtonSize::IconSm)
                                    .aria_label("First row")
                                    .on_click({
                                        let go_to = go_to.clone();
                                        move |_| go_to(0)
                                    })
                                    .child(ArrowUpIcon::new()),
                            )
                            .child(
                                Button::new()
                                    .r#type("button")
                                    .variant(ButtonVariant::Ghost)
                                    .size(ButtonSize::IconSm)
                                    .aria_label("Last row")
                                    .on_click(move |_| go_to(TOTAL - 1))
                                    .child(ArrowDownIcon::new()),
                            ),
                    )),
            )
            .child(
                html::tag()
                    .look(cn([
                        Look::new().h(px((VIEW_HEIGHT + ROW_HEIGHT) as f32)),
                        Look::new()
                            .hairline_t()
                            .border_color(theme().border)
                            .relative()
                            .overflow_scroll()
                            .focus_visible(|look| {
                                look.inset_ring(px(2.0), theme().ring.opacity(0.4))
                            }),
                    ]))
                    .role(Role::Table)
                    .aria_label("Movements")
                    .aria_row_count(TOTAL + 1)
                    .tabindex(0)
                    .on_mounted(move |event: FocusHandle| frame.set(Some(event)))
                    .on_scroll(follow_scroll)
                    .child(
                        div()
                            .look(cn([
                                Look::new().h(px(ROW_HEIGHT as f32)),
                                cn([
                                    grid_look(),
                                    Look::new()
                                        .bg(theme().card)
                                        .hairline_b()
                                        .border_color(theme().border)
                                        .text_color(theme().muted_foreground)
                                        .sticky()
                                        .top_0()
                                        .z(10)
                                        .text_xs()
                                        .line_height(rems(1.0))
                                        .font_weight(FontWeight::MEDIUM),
                                ]),
                            ]))
                            .role(Role::Row)
                            .child(
                                div()
                                    .look(Look::new())
                                    .role(Role::ColumnHeader)
                                    .child("Row"),
                            )
                            .child(
                                div()
                                    .look(Look::new())
                                    .role(Role::ColumnHeader)
                                    .child("Depot"),
                            )
                            .child(
                                div()
                                    .look(Look::new())
                                    .role(Role::ColumnHeader)
                                    .child("Kind"),
                            )
                            .child(
                                div()
                                    .look(Look::new().text_right())
                                    .role(Role::ColumnHeader)
                                    .child("Units"),
                            )
                            .child(
                                div()
                                    .look(Look::new().text_right())
                                    .role(Role::ColumnHeader)
                                    .child("Time"),
                            ),
                    )
                    .child(
                        div()
                            .look(cn([Look::new().relative().min_w(rems(36.0)), body_style()]))
                            .role(Role::RowGroup)
                            .children(window_of(first()).map(|index| row_view(index, marked()))),
                    ),
            )
            .child(
                div()
                    .look(cn([
                        hint_look(),
                        Look::new()
                            .hairline_t()
                            .border_color(theme().border)
                            .px_3()
                            .py_2()
                            .tabular(),
                    ]))
                    .child(drawn_text_of(first())),
            )
    }
}
