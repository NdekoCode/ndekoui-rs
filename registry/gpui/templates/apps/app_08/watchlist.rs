use gpui::{KeyDownEvent, Role};
use ndekoui_gpui::control::prevent_default;
use ndekoui_gpui::drawing::{RenderRoots, Roots, roots};
use ndekoui_gpui::html;
use ndekoui_gpui::prelude::*;

use crate::components::ui::input::Input;

use super::dom::focus_later;
use super::looks::{move_look_of, panel_title_look};
use super::model::{Desk, WatchRow};

const OPEN_ROW: &str = "[aria-label='Symbols, arrow keys move between them'] [aria-pressed='true']";

fn row_look() -> Look {
    Look::new()
        .flex()
        .w_full()
        .cursor_pointer()
        .items_center()
        .justify_between()
        .gap_2()
        .rounded(theme().radius_md)
        .px_2()
        .py_1p5()
        .text_left()
        .text_size(px(13.0))
        .transition(Moves::COLORS, 150, Curve::Default)
        .focus_visible(|look| look.ring(px(3.0), theme().ring.opacity(0.25)))
}

fn row_look_of(is_open: bool) -> Look {
    if is_open {
        return Look::new().bg(theme().foreground.opacity(0.07));
    }
    Look::new().hover(|look| look.bg(theme().foreground.opacity(0.03)))
}

fn step_of(key: &str) -> i64 {
    match key {
        "ArrowDown" => 1,
        "ArrowUp" => -1,
        _ => 0,
    }
}

struct WatchButton {
    key: Key,
    row: WatchRow,
    on_open: EventHandler<usize>,
}

component!(WatchButton);

impl WatchButton {
    #[track_caller]
    pub fn new(row: WatchRow) -> Self {
        Self {
            key: Key::here(),
            row,
            on_open: Callback::new(|_| {}),
        }
    }

    pub fn on_open(mut self, on_open: impl Fn(usize) + 'static) -> Self {
        self.on_open = Callback::new(on_open);
        self
    }
}

impl RenderOnce for WatchButton {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self { row, on_open, .. } = self;

        let index = row.index;
        html::button()
            .look(cn([row_look(), row_look_of(row.is_open)]))
            .aria_pressed(row.is_open)
            .on_click(move |_| on_open.call(index))
            .child(
                div()
                    .look(
                        Look::new()
                            .flex()
                            .min_w_0()
                            .flex_col()
                            .line_height(relative(1.25)),
                    )
                    .child(
                        div()
                            .look(Look::new().font_weight(FontWeight::MEDIUM))
                            .child(row.listing.symbol),
                    )
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .text_color(theme().muted_foreground)
                                    .truncate()
                                    .text_xs()
                                    .line_height(rems(1.0)),
                            )
                            .child(row.listing.name),
                    ),
            )
            .child(
                div()
                    .look(
                        Look::new()
                            .flex()
                            .flex_col()
                            .text_right()
                            .line_height(relative(1.25)),
                    )
                    .child(div().look(Look::new().tabular()).child(row.price.clone()))
                    .child(
                        div()
                            .look(cn([
                                Look::new().text_xs().line_height(rems(1.0)),
                                move_look_of(row.is_up),
                            ]))
                            .child(row.change.clone()),
                    ),
            )
    }
}

pub struct Watchlist {
    key: Key,
    desk: Signal<Desk>,
}

roots!(Watchlist);

#[allow(dead_code)]
impl Watchlist {
    #[track_caller]
    pub fn new(desk: Signal<Desk>) -> Self {
        Self {
            key: Key::here(),
            desk,
        }
    }
}

impl RenderRoots for Watchlist {
    fn render_roots(self, _: &mut Window, _: &mut App) -> Roots {
        let Self { desk, .. } = self;

        let desk = desk;
        let rows = desk.read().watch_rows();
        let is_empty = rows.is_empty();
        let query = desk.read().query.clone();
        let walk = {
            let desk = desk.clone();
            move |event: KeyDownEvent| {
                let step = step_of(&html::key_of(&event).to_string());
                if step == 0 {
                    return;
                }
                prevent_default();
                desk.write().step_listing(step);
                focus_later(OPEN_ROW);
            }
        };
        Roots::new()
            .child(div().look(panel_title_look()).child("Watchlist"))
            .child(
                div().look(Look::new().px_2().pb_2()).child(
                    Input::new()
                        .r#type("search")
                        .aria_label("Search the watchlist")
                        .placeholder("Symbol or company")
                        .value(query)
                        .on_value_change({
                            let desk = desk.clone();
                            move |text: String| desk.write().query = text
                        }),
                ),
            )
            .child(
                html::tag()
                    .look(
                        Look::new()
                            .flex()
                            .min_h_0()
                            .flex_1()
                            .flex_col()
                            .gap_px()
                            .overflow_y_scroll()
                            .px_1()
                            .pb_1(),
                    )
                    .role(Role::Group)
                    .aria_label("Symbols, arrow keys move between them")
                    .on_key_down(walk)
                    .children(rows.into_iter().map(|row| {
                        WatchButton::new(row.clone()).key(row.index).on_open({
                            let desk = desk.clone();
                            move |index: usize| desk.write().open_listing(index)
                        })
                    }))
                    .when(is_empty, |parent| {
                        parent.child(
                            div()
                                .look(
                                    Look::new()
                                        .text_color(theme().muted_foreground)
                                        .px_2()
                                        .py_6()
                                        .text_center()
                                        .text_xs()
                                        .line_height(rems(1.0)),
                                )
                                .child("No symbol matches this search."),
                        )
                    }),
            )
    }
}
