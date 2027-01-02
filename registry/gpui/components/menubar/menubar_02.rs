use gpui::{Bounds, canvas, fill, point, size};
use ndekoui_gpui::css::css_color;
use ndekoui_gpui::html;
use ndekoui_gpui::prelude::*;

use crate::components::ui::menubar::{
    Menubar, MenubarCheckboxItem, MenubarItem, MenubarMenu, MenubarRadioGroup, MenubarRadioItem,
    MenubarSeparator, MenubarShortcut,
};

fn frame_look() -> Look {
    Look::new()
        .bg(theme().background)
        .ring(theme().hairline, theme().border)
        .flex()
        .w_full()
        .min_w_0()
        .max_w(rems(36.0))
        .flex_col()
        .gap_1()
        .rounded(theme().radius_2xl)
        .p_1()
}

fn board_look() -> Look {
    Look::new()
        .bg(theme().card)
        .ring(theme().hairline, theme().border)
        .relative()
        .flex()
        .h_72()
        .items_center()
        .justify_center()
        .overflow_hidden()
        .rounded(theme().radius_xl)
}

fn shape_look() -> Look {
    Look::new()
        .absolute()
        .flex()
        .size_20()
        .cursor_pointer()
        .items_end()
        .justify_start()
        .rounded(theme().radius_lg)
        .p_1p5()
        .text_xs()
        .line_height(rems(1.0))
        .font_weight(FontWeight::MEDIUM)
        .transition(Moves::MOVE | Moves::OPACITY, 200, Curve::OutStrong)
        .focus_visible(|look| look.ring(px(3.0), theme().ring.opacity(0.4)))
        .motion_reduce(|look| look.no_transition())
}

fn picked_look() -> Look {
    Look::new()
        .outline(px(2.0), theme().primary)
        .outline_offset(px(2.0))
}

const STEP: i32 = 24;

const DOT_GAP_PX: f32 = 16.0;

const DOT_PX: f32 = 2.0;

fn dot_grid() -> impl IntoElement {
    let color = theme().foreground.opacity(0.14);
    let dot = size(px(DOT_PX), px(DOT_PX));
    let first = (DOT_GAP_PX - DOT_PX) / 2.0;
    let paint_dots = move |bounds: Bounds<Pixels>, (), window: &mut Window, _: &mut App| {
        let columns = (bounds.size.width / px(DOT_GAP_PX)).ceil() as usize;
        let rows = (bounds.size.height / px(DOT_GAP_PX)).ceil() as usize;
        for index in 0..columns * rows {
            let column = index % columns;
            let row = index / columns;
            let across = px(first + column as f32 * DOT_GAP_PX);
            let down = px(first + row as f32 * DOT_GAP_PX);
            let place = bounds.origin + point(across, down);
            let quad = fill(Bounds::new(place, dot), color);
            window.paint_quad(quad.corner_radii(px(DOT_PX / 2.0)));
        }
    };
    canvas(|_, _, _| (), paint_dots).absolute().inset_0()
}

const SERIES: [(&str, &str); 4] = [
    ("1", "First"),
    ("2", "Second"),
    ("3", "Third"),
    ("4", "Fourth"),
];

#[derive(Clone, Debug, PartialEq)]
struct Shape {
    name: &'static str,
    x: i32,
    y: i32,
    turn: i32,
    is_flipped: bool,
    series: String,
}

fn shape_of(name: &'static str, x: i32, y: i32, series: &str) -> Shape {
    Shape {
        name,
        x,
        y,
        turn: 0,
        is_flipped: false,
        series: series.to_string(),
    }
}

fn first_shapes() -> Vec<Shape> {
    vec![
        shape_of("Base", -48, 24, "1"),
        shape_of("Middle", 0, 0, "2"),
        shape_of("Top", 48, -24, "4"),
    ]
}

fn series_color_of(series: &str) -> Hsla {
    css_color(&format!("series-{series}"))
}

fn style_of(shape: &Shape) -> Look {
    let flip = flip_of(shape.is_flipped);
    let color = series_color_of(&shape.series);
    Look::new()
        .translate(px(shape.x as f32), px(shape.y as f32))
        .rotate(shape.turn as f32)
        .scale_x(flip as f32)
        .scale_y(1.0)
        .bg(mix(color, theme().card, 0.28))
}

fn flip_of(is_flipped: bool) -> i32 {
    match is_flipped {
        true => -1,
        false => 1,
    }
}

fn picked_look_of(is_picked: bool) -> Look {
    if is_picked {
        return picked_look();
    }
    Look::new()
}

fn brought_forward(shapes: &mut [Shape], name: &str) {
    let last = shapes.len().saturating_sub(1);
    let place = shapes.iter().position(|shape| shape.name == name);
    let Some(place) = place.filter(|place| *place < last) else {
        return;
    };
    shapes.swap(place, place + 1);
}

fn sent_backward(shapes: &mut [Shape], name: &str) {
    let place = shapes.iter().position(|shape| shape.name == name);
    let Some(place) = place.filter(|place| *place > 0) else {
        return;
    };
    shapes.swap(place, place - 1);
}

fn summary_of(shapes: &[Shape], name: &str) -> String {
    let place = shapes.iter().position(|shape| shape.name == name);
    let place = place.unwrap_or_default() + 1;
    let count = shapes.len();
    format!("{name}, layer {place} of {count}")
}

pub struct Menubar02 {
    key: Key,
}

component!(Menubar02);
ndekoui_gpui::default_new!(Menubar02);

#[allow(dead_code)]
impl Menubar02 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for Menubar02 {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let shapes = use_signal(window, cx, first_shapes);
        let picked = use_signal(window, cx, || "Middle");
        let has_grid = use_signal(window, cx, || true);
        let change = {
            let picked = picked.clone();
            let shapes = shapes.clone();
            move |edit: fn(&mut Shape)| {
                let mut listed = shapes.write();
                let found = listed.iter_mut().find(|shape| shape.name == picked());
                if let Some(shape) = found {
                    edit(shape);
                }
            }
        };
        let paint = {
            let picked = picked.clone();
            let shapes = shapes.clone();
            move |series: String| {
                let mut listed = shapes.write();
                let found = listed.iter_mut().find(|shape| shape.name == picked());
                if let Some(shape) = found {
                    shape.series = series;
                }
            }
        };
        let listed = shapes.cloned();
        let current = listed.iter().find(|shape| shape.name == picked());
        let series = current
            .map(|shape| shape.series.clone())
            .unwrap_or_default();
        let is_front = listed.last().is_some_and(|shape| shape.name == picked());
        let is_back = listed.first().is_some_and(|shape| shape.name == picked());
        let summary = summary_of(&listed, picked());
        div()
            .look(frame_look())
            .child(
                Menubar::new()
                    .look(
                        Look::new()
                            .bg(transparent_black())
                            .shadow_none()
                            .ring_width(px(0.0)),
                    )
                    .label("Shape editor")
                    .child(
                        MenubarMenu::new()
                            .value("arrange")
                            .label("Arrange")
                            .child(
                                MenubarItem::new()
                                    .disabled(is_front)
                                    .on_click({
                                        let picked = picked.clone();
                                        let shapes = shapes.clone();
                                        move |_| brought_forward(&mut shapes.write(), picked())
                                    })
                                    .child("Bring forward"),
                            )
                            .child(
                                MenubarItem::new()
                                    .disabled(is_back)
                                    .on_click({
                                        let picked = picked.clone();
                                        let shapes = shapes.clone();
                                        move |_| sent_backward(&mut shapes.write(), picked())
                                    })
                                    .child("Send backward"),
                            )
                            .child(MenubarSeparator::new())
                            .child(
                                MenubarItem::new()
                                    .on_click({
                                        let change = change.clone();
                                        move |_| change(|shape| shape.x -= STEP)
                                    })
                                    .child("Move left"),
                            )
                            .child(
                                MenubarItem::new()
                                    .on_click({
                                        let change = change.clone();
                                        move |_| change(|shape| shape.x += STEP)
                                    })
                                    .child("Move right"),
                            ),
                    )
                    .child(
                        MenubarMenu::new()
                            .value("turn")
                            .label("Turn")
                            .child(
                                MenubarItem::new()
                                    .on_click({
                                        let change = change.clone();
                                        move |_| change(|shape| shape.turn += 45)
                                    })
                                    .child("Turn right")
                                    .child(MenubarShortcut::new().child("45 deg")),
                            )
                            .child(
                                MenubarItem::new()
                                    .on_click({
                                        let change = change.clone();
                                        move |_| change(|shape| shape.turn -= 45)
                                    })
                                    .child("Turn left")
                                    .child(MenubarShortcut::new().child("45 deg")),
                            )
                            .child(
                                MenubarItem::new()
                                    .on_click(move |_| {
                                        change(|shape| {
                                            shape.is_flipped = !shape.is_flipped;
                                        })
                                    })
                                    .child("Flip"),
                            ),
                    )
                    .child(
                        MenubarMenu::new().value("colour").label("Colour").child(
                            MenubarRadioGroup::new()
                                .value(series)
                                .on_value_change(move |next: String| paint(next))
                                .children(SERIES.into_iter().map(|(value, name)| {
                                    MenubarRadioItem::new()
                                        .key(value)
                                        .value(value)
                                        .child(
                                            div().look(
                                                Look::new()
                                                    .size_3()
                                                    .rounded_full()
                                                    .bg(series_color_of(value)),
                                            ),
                                        )
                                        .child(name)
                                })),
                        ),
                    )
                    .child(
                        MenubarMenu::new()
                            .value("view")
                            .label("View")
                            .child(
                                MenubarCheckboxItem::new()
                                    .checked(has_grid())
                                    .on_checked_change(move |next: bool| has_grid.set(next))
                                    .child("Dots"),
                            )
                            .child(MenubarSeparator::new())
                            .child(
                                MenubarItem::new()
                                    .on_click(move |_| shapes.set(first_shapes()))
                                    .child("Reset every shape"),
                            ),
                    ),
            )
            .child(
                div()
                    .look(board_look())
                    .when(has_grid(), |board| board.child(dot_grid()))
                    .children(listed.into_iter().map(|shape| {
                        html::button()
                            .key(shape.name)
                            .look(cn([
                                cn([shape_look(), picked_look_of(shape.name == picked())]),
                                style_of(&shape),
                            ]))
                            .aria_pressed(shape.name == picked())
                            .on_click({
                                let picked = picked.clone();
                                let shape = shape.clone();
                                move |_| picked.set(shape.name)
                            })
                            .child(shape.name)
                    })),
            )
            .child(
                div()
                    .look(
                        Look::new()
                            .text_color(theme().muted_foreground)
                            .px_3()
                            .py_1p5()
                            .text_xs()
                            .line_height(rems(1.0)),
                    )
                    .child(summary),
            )
    }
}
