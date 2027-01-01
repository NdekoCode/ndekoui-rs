use gpui::{Bounds, ClickEvent, Role, canvas, fill, point, size};
use ndekoui_gpui::html;
use ndekoui_gpui::prelude::*;

use crate::components::ui::context_menu::{
    ContextMenu, ContextMenuCheckboxItem, ContextMenuContent, ContextMenuGroup,
    ContextMenuGroupLabel, ContextMenuItem, ContextMenuRadioGroup, ContextMenuRadioItem,
    ContextMenuSeparator, ContextMenuShortcut, ContextMenuTrigger,
};

fn frame_look() -> Look {
    Look::new()
        .bg(theme().background)
        .ring(theme().hairline, theme().border)
        .w_full()
        .min_w_0()
        .max_w(rems(42.0))
        .rounded(theme().radius_2xl)
        .p_1()
}

fn plan_look() -> Look {
    Look::new()
        .bg(theme().card)
        .ring(theme().hairline, theme().border)
        .relative()
        .h_72()
        .overflow_hidden()
        .rounded(theme().radius_xl)
}

const GRID_PX: f32 = 24.0;

fn grid_lines() -> impl IntoElement {
    let color = theme().foreground.opacity(0.09);
    let paint_lines = move |bounds: Bounds<Pixels>, (), window: &mut Window, _: &mut App| {
        let columns = (bounds.size.width / px(GRID_PX)).ceil() as usize;
        let rows = (bounds.size.height / px(GRID_PX)).ceil() as usize;
        for column in 0..columns {
            let left = bounds.origin + point(px(column as f32 * GRID_PX), px(0.0));
            let line = Bounds::new(left, size(px(1.0), bounds.size.height));
            window.paint_quad(fill(line, color));
        }
        for row in 0..rows {
            let top = bounds.origin + point(px(0.0), px(row as f32 * GRID_PX));
            let line = Bounds::new(top, size(bounds.size.width, px(1.0)));
            window.paint_quad(fill(line, color));
        }
    };
    canvas(|_, _, _| (), paint_lines).absolute().inset_0()
}

fn drawing_look() -> Look {
    Look::new()
        .absolute()
        .inset_0()
        .transition(Moves::MOVE, 200, Curve::OutStrong)
        .motion_reduce(|look| look.no_transition())
}

fn room_look() -> Look {
    Look::new()
        .border_color(theme().foreground.opacity(0.4))
        .absolute()
        .flex()
        .flex_col()
        .items_center()
        .justify_center()
        .rounded(theme().radius_sm)
        .border_1()
        .text_center()
}

const ZOOMS: [(&str, &str); 4] = [
    ("0.75", "75%"),
    ("1", "100%"),
    ("1.25", "125%"),
    ("1.5", "150%"),
];

const DEFAULT_ZOOM: &str = "1";

#[derive(Clone, Copy)]
struct Room {
    name: &'static str,
    area: &'static str,
    place: fn() -> Look,
}

const ROOMS: [Room; 5] = [
    Room {
        name: "Kitchen",
        area: "14 m2",
        place: || {
            Look::new()
                .left(relative(0.12))
                .top(relative(0.14))
                .w(relative(0.3))
                .h(relative(0.36))
        },
    },
    Room {
        name: "Living room",
        area: "26 m2",
        place: || {
            Look::new()
                .left(relative(0.42))
                .top(relative(0.14))
                .w(relative(0.44))
                .h(relative(0.46))
        },
    },
    Room {
        name: "Bath",
        area: "5 m2",
        place: || {
            Look::new()
                .left(relative(0.12))
                .top_1_2()
                .w(relative(0.16))
                .h(relative(0.36))
        },
    },
    Room {
        name: "Hall",
        area: "7 m2",
        place: || {
            Look::new()
                .left(relative(0.28))
                .top_1_2()
                .w(relative(0.14))
                .h(relative(0.36))
        },
    },
    Room {
        name: "Bedroom",
        area: "17 m2",
        place: || {
            Look::new()
                .left(relative(0.42))
                .top_3_5()
                .w(relative(0.44))
                .h(relative(0.26))
        },
    },
];

fn zoom_text_of(zoom: &str) -> &'static str {
    let found = ZOOMS.iter().find(|(value, _)| *value == zoom);
    found.map(|(_, label)| *label).unwrap_or("100%")
}

fn summary_of(zoom: &str, has_grid: bool, has_areas: bool) -> String {
    let mut parts = vec![format!("Zoom {}", zoom_text_of(zoom))];
    if has_grid {
        parts.push("grid shown".to_string());
    }
    if has_areas {
        parts.push("areas shown".to_string());
    }
    parts.join(", ")
}

fn faded_unless(is_shown: bool) -> Look {
    if is_shown {
        return Look::new().opacity(1.0);
    }
    Look::new().opacity(0.0)
}

pub struct ContextMenu02 {
    key: Key,
}

component!(ContextMenu02);
ndekoui_gpui::default_new!(ContextMenu02);

#[allow(dead_code)]
impl ContextMenu02 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for ContextMenu02 {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let zoom = use_signal(window, cx, || DEFAULT_ZOOM.to_string());
        let has_grid = use_signal(window, cx, || true);
        let has_names = use_signal(window, cx, || true);
        let has_areas = use_signal(window, cx, || false);
        let reset = {
            let has_areas = has_areas.clone();
            let has_grid = has_grid.clone();
            let has_names = has_names.clone();
            let zoom = zoom.clone();
            move |_: ClickEvent| {
                zoom.set(DEFAULT_ZOOM.to_string());
                has_grid.set(true);
                has_names.set(true);
                has_areas.set(false);
            }
        };
        let scale = zoom.read().parse::<f32>().unwrap_or(1.0);
        let summary = summary_of(&zoom.read(), has_grid(), has_areas());
        div()
            .look(frame_look())
            .child(
                ContextMenu::new()
                    .child(
                        ContextMenuTrigger::new().child(
                            html::tag()
                                .look(cn([
                                    plan_look(),
                                    Look::new().focus_visible(|look| {
                                        look.ring(px(3.0), theme().ring.opacity(0.25))
                                    }),
                                ]))
                                .role(Role::Image)
                                .tabindex(0)
                                .aria_label("Floor plan of a two room flat")
                                .child(
                                    div()
                                        .look(cn([
                                            Look::new().absolute().inset_0().transition(
                                                Moves::OPACITY,
                                                200,
                                                Curve::Default,
                                            ),
                                            faded_unless(has_grid()),
                                        ]))
                                        .data("aria-hidden", true)
                                        .child(grid_lines()),
                                )
                                .child(
                                    div()
                                        .look(cn([drawing_look(), Look::new().scale(scale)]))
                                        .children(ROOMS.into_iter().map(|room| {
                                            div()
                                                .id(room.name)
                                                .look(cn([room_look(), (room.place)()]))
                                                .child(
                                                    div()
                                                        .look(cn([
                                                            Look::new()
                                                                .max_w_full()
                                                                .truncate()
                                                                .px_1()
                                                                .text_xs()
                                                                .line_height(rems(1.0))
                                                                .font_weight(FontWeight::MEDIUM)
                                                                .transition(
                                                                    Moves::OPACITY,
                                                                    150,
                                                                    Curve::Default,
                                                                ),
                                                            faded_unless(has_names()),
                                                        ]))
                                                        .child(room.name),
                                                )
                                                .when(has_areas(), |parent| {
                                                    parent.child(
                                                        div()
                                                            .look(
                                                                Look::new()
                                                                    .text_color(
                                                                        theme().muted_foreground,
                                                                    )
                                                                    .text_size(px(11.0))
                                                                    .tabular()
                                                                    .transition(
                                                                        Moves::OPACITY,
                                                                        150,
                                                                        Curve::Default,
                                                                    )
                                                                    .starting(|look| {
                                                                        look.opacity(0.0)
                                                                    }),
                                                            )
                                                            .child(room.area),
                                                    )
                                                })
                                        })),
                                ),
                        ),
                    )
                    .child(
                        ContextMenuContent::new()
                            .look(Look::new().min_w_56())
                            .label("Plan view")
                            .child(
                                ContextMenuCheckboxItem::new()
                                    .checked(has_grid())
                                    .on_checked_change(move |next: bool| has_grid.set(next))
                                    .child("Grid"),
                            )
                            .child(
                                ContextMenuCheckboxItem::new()
                                    .checked(has_names())
                                    .on_checked_change(move |next: bool| has_names.set(next))
                                    .child("Room names"),
                            )
                            .child(
                                ContextMenuCheckboxItem::new()
                                    .checked(has_areas())
                                    .on_checked_change(move |next: bool| has_areas.set(next))
                                    .child("Room areas"),
                            )
                            .child(ContextMenuSeparator::new())
                            .child(
                                ContextMenuGroup::new()
                                    .child(ContextMenuGroupLabel::new().child("Zoom"))
                                    .child(
                                        ContextMenuRadioGroup::new()
                                            .value(zoom())
                                            .on_value_change(move |next: String| zoom.set(next))
                                            .children(ZOOMS.into_iter().map(|(value, label)| {
                                                ContextMenuRadioItem::new()
                                                    .key(value)
                                                    .value(value)
                                                    .child(label)
                                            })),
                                    ),
                            )
                            .child(ContextMenuSeparator::new())
                            .child(
                                ContextMenuItem::new()
                                    .on_click(reset)
                                    .child("Reset the view")
                                    .child(ContextMenuShortcut::new().child("0")),
                            ),
                    ),
            )
            .child(
                div()
                    .look(
                        Look::new()
                            .text_color(theme().muted_foreground)
                            .flex()
                            .flex_wrap()
                            .items_center()
                            .justify_between()
                            .gap_x_4()
                            .gap_y_1()
                            .px_3()
                            .py_2()
                            .text_xs()
                            .line_height(rems(1.0)),
                    )
                    .child(div().child("Right press or hold the plan to change the view."))
                    .child(div().look(Look::new().tabular()).child(summary)),
            )
    }
}
