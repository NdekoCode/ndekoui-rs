use gpui::{KeyDownEvent, Role};
use ndekoui_gpui::control::prevent_default;
use ndekoui_gpui::html;
use ndekoui_gpui::prelude::*;

use crate::components::ui::segments::{Segment, Segments};

use super::dom::focus_later;
use super::model::{FILTERS, Fleet, VehicleRow};
use super::parts::{BatteryMeter, EmptyList, SearchField, StatusBadge};

const OPEN_ROW: &str = "[aria-label='Vehicles'] [aria-pressed='true']";

fn row_look() -> Look {
    Look::new()
        .grid()
        .w_full()
        .cursor_pointer()
        .grid_columns(&[Track::Rem(1.75), Track::Fr(1.0), Track::Auto])
        .items_center()
        .gap_x_2p5()
        .rounded(theme().radius_lg)
        .p_2()
        .text_left()
        .transition(Moves::COLORS, 150, Curve::Default)
        .focus_visible(|look| look.ring(px(3.0), theme().ring.opacity(0.25)))
}

fn row_look_of(is_selected: bool) -> Look {
    if is_selected {
        return Look::new().bg(theme().primary.opacity(0.08));
    }
    Look::new().hover(|look| look.bg(theme().foreground.opacity(0.04)))
}

fn step_of(key: &str) -> i64 {
    match key {
        "ArrowDown" => 1,
        "ArrowUp" => -1,
        _ => 0,
    }
}

fn filter_segments() -> Vec<Segment> {
    let filters = FILTERS.into_iter();
    let segments = filters.map(|filter| Segment::new(filter.label(), filter.label()));
    segments.collect()
}

struct VehicleButton {
    key: Key,
    row: VehicleRow,
    on_select: EventHandler<u32>,
}

component!(VehicleButton);

impl VehicleButton {
    #[track_caller]
    pub fn new(row: VehicleRow) -> Self {
        Self {
            key: Key::here(),
            row,
            on_select: Callback::new(|_| {}),
        }
    }

    pub fn on_select(mut self, on_select: impl Fn(u32) + 'static) -> Self {
        self.on_select = Callback::new(on_select);
        self
    }
}

impl RenderOnce for VehicleButton {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self { row, on_select, .. } = self;

        let id = row.id;
        html::button()
            .look(cn([row_look(), row_look_of(row.is_selected)]))
            .aria_pressed(row.is_selected)
            .data(format!("vehicle={id}"), true)
            .on_click({
                let id = id.clone();
                move |_| on_select.call(id)
            })
            .child(
                div()
                    .look(
                        Look::new()
                            .bg(theme().foreground.opacity(0.06))
                            .flex()
                            .size_7()
                            .items_center()
                            .justify_center()
                            .rounded_full()
                            .text_xs()
                            .line_height(rems(1.0))
                            .font_weight(FontWeight::SEMIBOLD)
                            .tabular(),
                    )
                    .child(id.to_string()),
            )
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
                            .look(
                                Look::new()
                                    .truncate()
                                    .text_size(px(13.0))
                                    .font_weight(FontWeight::MEDIUM),
                            )
                            .child(row.name),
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
                            .child(row.line.clone()),
                    ),
            )
            .child(
                div()
                    .look(Look::new().flex().flex_col().items_end().gap_1())
                    .child(StatusBadge::new(row.status))
                    .child(BatteryMeter::new().battery(row.battery)),
            )
    }
}

pub struct FleetList {
    key: Key,
    fleet: Signal<Fleet>,
}

component!(FleetList);

#[allow(dead_code)]
impl FleetList {
    #[track_caller]
    pub fn new(fleet: Signal<Fleet>) -> Self {
        Self {
            key: Key::here(),
            fleet,
        }
    }
}

impl RenderOnce for FleetList {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self { fleet, .. } = self;

        let fleet = fleet;
        let rows = fleet.read().vehicle_rows();
        let is_empty = rows.is_empty();
        let query = fleet.read().query.clone();
        let filter = fleet.read().filter.label();
        let walk = {
            let fleet = fleet.clone();
            move |event: KeyDownEvent| {
                let step = step_of(&html::key_of(&event).to_string());
                if step == 0 {
                    return;
                }
                prevent_default();
                fleet.write().step_selected(step);
                focus_later(OPEN_ROW);
            }
        };
        div()
            .look(Look::new().flex().flex_col().gap_2())
            .child(
                SearchField::new()
                    .label("Search a vehicle")
                    .value(query)
                    .on_change({
                        let fleet = fleet.clone();
                        move |text: String| fleet.write().query = text
                    }),
            )
            .child(
                Segments::new()
                    .look(Look::new().w_full())
                    .label("Status")
                    .value(filter)
                    .segments(filter_segments())
                    .on_value_change({
                        let fleet = fleet.clone();
                        move |label: String| fleet.write().show_filter(&label)
                    })
                    .item_look(Look::new().flex_1()),
            )
            .when(is_empty, |parent| {
                parent.child(
                    EmptyList::new()
                        .title("No vehicle here")
                        .line("Try another name, or look at the whole fleet again.")
                        .action("Show all vehicles")
                        .on_action({
                            let fleet = fleet.clone();
                            move |()| fleet.write().clear_filters()
                        }),
                )
            })
            .child(
                html::tag()
                    .look(Look::new().flex().flex_col().gap_px())
                    .role(Role::Group)
                    .aria_label("Vehicles")
                    .on_key_down(walk)
                    .children(rows.into_iter().map(|row| {
                        VehicleButton::new(row.clone())
                            .key(row.id.to_string())
                            .on_select({
                                let fleet = fleet.clone();
                                move |id: u32| fleet.write().selected = Some(id)
                            })
                    })),
            )
    }
}
