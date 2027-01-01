use gpui::{FocusHandle, KeyDownEvent, Role};
use ndekoui_gpui::control::prevent_default;
use ndekoui_gpui::css::css_color;
use ndekoui_gpui::html::PointerEvent;
use ndekoui_gpui::icons::{BrushIcon, EraserIcon, EyeIcon, UndoIcon};
use ndekoui_gpui::prelude::*;
use ndekoui_gpui::{html, page};

use crate::components::lib::words::count_of;
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::components::ui::live_region::LiveRegion;
use crate::components::ui::segments::{Segment, Segments};
use crate::components::ui::spinner::Spinner;

use super::parts::panel::{PanelCard, hint_look, use_delay};

const COLUMNS: usize = 24;

const ROWS: usize = 16;

const CELLS: usize = COLUMNS * ROWS;

const WORK_MS: u64 = 1_100;

fn stage_look() -> Look {
    Look::new()
        .relative()
        .grid()
        .aspect_ratio(3.0 / 2.0)
        .w_full()
        .cursor_crosshair()
        .grid_cols(24)
        .grid_rows(16)
        .overflow_hidden()
        .rounded(theme().radius_lg)
        .select_none()
        .focus_visible(|look| look.ring(px(3.0), theme().ring.opacity(0.4)))
}

fn cell_look() -> Look {
    Look::new()
        .pointer_events_none()
        .relative()
        .transition(Moves::COLORS, 300, Curve::Default)
}

const SKY: &str = "color-mix(in oklab, var(--series-2) 22%, var(--card))";

const CLOUD: &str = "color-mix(in oklab, var(--series-2) 6%, var(--card))";

const FIELD: &str = "color-mix(in oklab, var(--series-3) 42%, var(--card))";

const FIELD_DARK: &str = "color-mix(in oklab, var(--series-3) 62%, var(--card))";

const WALL: &str = "color-mix(in oklab, var(--series-4) 38%, var(--card))";

const ROOF: &str = "color-mix(in oklab, var(--series-5) 72%, var(--card))";

const WATER: &str = "color-mix(in oklab, var(--series-2) 58%, var(--card))";

const FLOWER: &str = "color-mix(in oklab, var(--series-4) 80%, var(--card))";

#[derive(Clone, Copy, PartialEq, Eq)]
enum Fill {
    Erase,
    Water,
    Flowers,
}

const FILLS: [(Fill, &str, &str); 3] = [
    (Fill::Erase, "erase", "Remove it"),
    (Fill::Water, "water", "Add water"),
    (Fill::Flowers, "flowers", "Add flowers"),
];

type Mask = [bool; CELLS];

type Patch = [Option<Fill>; CELLS];

const NO_PATCH: Patch = [None; CELLS];

const NO_MASK: Mask = [false; CELLS];

fn fill_of(value: &str) -> Fill {
    let found = FILLS.iter().find(|(_, name, _)| *name == value);
    match found {
        Some((fill, _, _)) => *fill,
        None => Fill::Erase,
    }
}

fn fill_segments() -> Vec<Segment> {
    let segments = FILLS.iter();
    segments
        .map(|(_, name, label)| Segment::new(*name, *label))
        .collect()
}

fn is_in_box(column: usize, row: usize, from: (usize, usize), to: (usize, usize)) -> bool {
    let is_across = (from.0..=to.0).contains(&column);
    let is_down = (from.1..=to.1).contains(&row);
    is_across && is_down
}

fn background_at(column: usize, row: usize) -> &'static str {
    if row < 9 {
        return SKY;
    }
    let is_tuft = (column * 5 + row * 3).is_multiple_of(7);
    if is_tuft {
        return FIELD_DARK;
    }
    FIELD
}

fn is_roof(column: usize, row: usize) -> bool {
    let is_level = (4..=6).contains(&row);
    if !is_level {
        return false;
    }
    let reach = row - 3;
    let distance = column.abs_diff(16);
    distance <= reach
}

fn scene_at(column: usize, row: usize) -> &'static str {
    if is_roof(column, row) {
        return ROOF;
    }
    if is_in_box(column, row, (14, 7), (18, 11)) {
        return WALL;
    }
    let is_cloud = is_in_box(column, row, (3, 3), (8, 3)) || is_in_box(column, row, (4, 2), (6, 2));
    if is_cloud {
        return CLOUD;
    }
    background_at(column, row)
}

fn filled_at(fill: Fill, column: usize, row: usize) -> &'static str {
    match fill {
        Fill::Erase => background_at(column, row),
        Fill::Water => WATER,
        Fill::Flowers => {
            let is_flower = (column * 3 + row * 5).is_multiple_of(4);
            if is_flower {
                return FLOWER;
            }
            background_at(column, row)
        }
    }
}

fn color_at(index: usize, patch: &Patch, shows_original: bool) -> &'static str {
    let column = index % COLUMNS;
    let row = index / COLUMNS;
    let original = scene_at(column, row);
    if shows_original {
        return original;
    }
    match patch[index] {
        Some(fill) => filled_at(fill, column, row),
        None => original,
    }
}

fn cell_style_of(color: &str) -> Look {
    Look::new().bg(css_color(color))
}

fn cell_at(x: f64, y: f64, width: f64, height: f64) -> usize {
    let column = (x / width * COLUMNS as f64).floor();
    let row = (y / height * ROWS as f64).floor();
    let column = column.clamp(0.0, (COLUMNS - 1) as f64);
    let row = row.clamp(0.0, (ROWS - 1) as f64);
    row as usize * COLUMNS + column as usize
}

fn brushed(mask: &Mask, center: usize, reach: usize, is_painting: bool) -> Mask {
    let mut next = *mask;
    let center_column = center % COLUMNS;
    let center_row = center / COLUMNS;
    for (index, cell) in next.iter_mut().enumerate() {
        let across = (index % COLUMNS).abs_diff(center_column);
        let down = (index / COLUMNS).abs_diff(center_row);
        let is_near = across.max(down) <= reach;
        if is_near {
            *cell = is_painting;
        }
    }
    next
}

fn stroke_between(from: usize, to: usize) -> Vec<usize> {
    let from_column = (from % COLUMNS) as f64;
    let from_row = (from / COLUMNS) as f64;
    let across = (to % COLUMNS) as f64 - from_column;
    let down = (to / COLUMNS) as f64 - from_row;
    let longest = across.abs().max(down.abs());
    let steps = longest.max(1.0);
    let mut cells = Vec::new();
    for step in 1..=steps as usize {
        let share = step as f64 / steps;
        let column = (from_column + across * share).round() as usize;
        let row = (from_row + down * share).round() as usize;
        cells.push(row * COLUMNS + column);
    }
    cells
}

fn patched(patch: &Patch, mask: &Mask, fill: Fill) -> Patch {
    let mut next = *patch;
    for (index, is_masked) in mask.iter().enumerate() {
        if *is_masked {
            next[index] = Some(fill);
        }
    }
    next
}

fn moved(cursor: usize, key: &str) -> Option<usize> {
    let column = cursor % COLUMNS;
    let row = cursor / COLUMNS;
    let (column, row) = match key {
        "ArrowLeft" => (column.saturating_sub(1), row),
        "ArrowRight" => ((column + 1).min(COLUMNS - 1), row),
        "ArrowUp" => (column, row.saturating_sub(1)),
        "ArrowDown" => (column, (row + 1).min(ROWS - 1)),
        _ => return None,
    };
    Some(row * COLUMNS + column)
}

fn reach_of(size: &str) -> usize {
    match size {
        "small" => 0,
        "large" => 2,
        _ => 1,
    }
}

fn size_segments() -> Vec<Segment> {
    vec![
        Segment::new("small", "Small"),
        Segment::new("medium", "Medium"),
        Segment::new("large", "Large"),
    ]
}

fn mask_line_of(count: usize) -> String {
    if count == 0 {
        return "Paint over the part to change.".to_string();
    }
    let squares = count_of(count, "square", None);
    format!("{squares} selected")
}

fn tool_variant_of(is_on: bool) -> ButtonVariant {
    if is_on {
        return ButtonVariant::Secondary;
    }
    ButtonVariant::Ghost
}

pub struct AiStudio08 {
    key: Key,
}

component!(AiStudio08);
ndekoui_gpui::default_new!(AiStudio08);

#[allow(dead_code)]
impl AiStudio08 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for AiStudio08 {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let mask = use_signal(window, cx, || NO_MASK);
        let patch = use_signal(window, cx, || NO_PATCH);
        let past = use_signal(window, cx, Vec::<Patch>::new);
        let fill = use_signal(window, cx, || "erase".to_string());
        let size = use_signal(window, cx, || "medium".to_string());
        let is_painting = use_signal(window, cx, || true);
        let is_down = use_signal(window, cx, || false);
        let is_working = use_signal(window, cx, || false);
        let shows_original = use_signal(window, cx, || false);
        let cursor = use_signal(window, cx, || 5 * COLUMNS + 16);
        let has_keys = use_signal(window, cx, || false);
        let stage = use_signal(window, cx, || None::<FocusHandle>);
        let notice = use_signal(window, cx, String::new);
        let masked = mask.read().iter().filter(|cell| **cell).count();
        let working = is_working();
        let has_past = !past.read().is_empty();
        let original = shows_original();

        use_delay(window, cx, is_working, WORK_MS, {
            let fill = fill.clone();
            let is_working = is_working.clone();
            let mask = mask.clone();
            let notice = notice.clone();
            let past = past.clone();
            let patch = patch.clone();
            move || {
                let before = *patch.peek();
                let next = patched(&before, &mask.peek(), fill_of(&fill.peek()));
                past.write().push(before);
                patch.set(next);
                mask.set(NO_MASK);
                is_working.set(false);
                notice.set("The selected part was redrawn".to_string());
            }
        });

        let brush_at = {
            let cursor = cursor.clone();
            let is_painting = is_painting.clone();
            let mask = mask.clone();
            let size = size.clone();
            move |cell: usize| {
                let reach = reach_of(&size.peek());
                let next = brushed(&mask.peek(), cell, reach, *is_painting.peek());
                mask.set(next);
                cursor.set(cell);
            }
        };
        let drag_to = {
            let brush_at = brush_at.clone();
            let cursor = cursor.clone();
            move |cell: usize| {
                let start = *cursor.peek();
                for passed in stroke_between(start, cell) {
                    brush_at(passed);
                }
            }
        };
        let paint_from = {
            let brush_at = brush_at.clone();
            let is_working = is_working.clone();
            let stage = stage.clone();
            move |event: PointerEvent, is_start: bool| {
                if *is_working.peek() {
                    return;
                }
                let position = event.client_coordinates();
                let node = stage.peek().clone();
                spawn({
                    let brush_at = brush_at.clone();
                    let drag_to = drag_to.clone();
                    async move {
                        let Some(node) = node else {
                            return;
                        };
                        let Ok(rect) = page::rect_of(&node) else {
                            return;
                        };
                        let x = position.x - rect.origin.x;
                        let y = position.y - rect.origin.y;
                        let cell = cell_at(x, y, rect.size.width, rect.size.height);
                        if is_start {
                            brush_at(cell);
                            return;
                        }
                        drag_to(cell);
                    }
                });
            }
        };
        let press = {
            let cursor = cursor.clone();
            let has_keys = has_keys.clone();
            let is_working = is_working.clone();
            move |event: KeyDownEvent| {
                let key = html::key_of(&event).to_string();
                let is_brush_key = key == " " || key == "Enter";
                if is_brush_key {
                    prevent_default();
                    let cell = *cursor.peek();
                    if !*is_working.peek() {
                        brush_at(cell);
                    }
                    return;
                }
                let Some(next) = moved(*cursor.peek(), &key) else {
                    return;
                };
                prevent_default();
                has_keys.set(true);
                cursor.set(next);
            }
        };
        let undo = {
            let notice = notice.clone();
            let patch = patch.clone();
            let shows_original = shows_original.clone();
            move |_| {
                let last = past.write().pop();
                if let Some(last) = last {
                    patch.set(last);
                    shows_original.set(false);
                    notice.set("Last change undone".to_string());
                }
            }
        };

        PanelCard::new()
            .look(Look::new().max_w(rems(36.0)))
            .title("Edit a part of the picture")
            .hint("Only what you paint over is redrawn.")
            .note("Simulated edit on a small drawn scene.")
            .action(
                Button::new()
                    .variant(ButtonVariant::Ghost)
                    .disabled(!has_past || working)
                    .on_click(undo)
                    .child(UndoIcon::new())
                    .child("Undo")
                    .into_any_element(),
            )
            .child(
                div()
                    .look(Look::new().flex().flex_wrap().items_center().gap_2())
                    .child(
                        div()
                            .look(Look::new().flex().gap_1())
                            .role(Role::Group)
                            .aria_label("Tool")
                            .child(
                                Button::new()
                                    .size(ButtonSize::Sm)
                                    .variant(tool_variant_of(is_painting()))
                                    .aria_pressed(is_painting())
                                    .on_click({
                                        let is_painting = is_painting.clone();
                                        move |_| is_painting.set(true)
                                    })
                                    .child(BrushIcon::new())
                                    .child("Paint"),
                            )
                            .child(
                                Button::new()
                                    .size(ButtonSize::Sm)
                                    .variant(tool_variant_of(!is_painting()))
                                    .aria_pressed(!is_painting())
                                    .on_click(move |_| is_painting.set(false))
                                    .child(EraserIcon::new())
                                    .child("Rub out"),
                            ),
                    )
                    .child(
                        Segments::new()
                            .value(size())
                            .segments(size_segments())
                            .label("Brush size")
                            .on_value_change(move |next: String| size.set(next)),
                    ),
            )
            .child(
                div()
                    .look(Look::new().relative())
                    .child(
                        html::tag()
                            .look(stage_look())
                            .tabindex(0)
                            .aria_label(
                                "Picture of a house in a field. Use the arrow keys to move and Space to paint.",
                            )
                            .on_mounted(move |event| stage.set(Some(event)))
                            .on_pointer_down({
                                let has_keys = has_keys.clone();
                                let is_down = is_down.clone();
                                let paint_from = paint_from.clone();
                                move |event| {
                                    is_down.set(true);
                                    has_keys.set(false);
                                    paint_from(event, true);
                                }
                            })
                            .on_pointer_move({
                                let is_down = is_down.clone();
                                move |event| {
                                    if *is_down.peek() {
                                        paint_from(event, false);
                                    }
                                }
                            })
                            .on_pointer_up({
                                let is_down = is_down.clone();
                                move |_| is_down.set(false)
                            })
                            .on_pointer_cancel({
                                let is_down = is_down.clone();
                                move |_| is_down.set(false)
                            })
                            .on_pointer_leave(move |_| is_down.set(false))
                            .on_blur({
                                let has_keys = has_keys.clone();
                                move |_| has_keys.set(false)
                            })
                            .on_key_down(press)
                            .children(
                                (0..CELLS)
                                    .map(|index| {
                                        div()
                                            .id(index)
                                            .look(
                                                cn([
                                                    cell_look(),
                                                    cell_style_of(color_at(index, &patch.read(), original)),
                                                ]),
                                            )
                                            .data("aria-hidden", true)
                                            .when(
                                                mask.read()[index],
                                                |parent| {
                                                    parent
                                                        .child(
                                                            div()
                                                                .look(
                                                                    Look::new()
                                                                        .bg(theme().primary.opacity(0.55))
                                                                        .absolute()
                                                                        .inset_0(),
                                                                ),
                                                        )
                                                },
                                            )
                                            .when(
                                                has_keys() && cursor() == index,
                                                |parent| {
                                                    parent
                                                        .child(
                                                            div()
                                                                .look(
                                                                    Look::new()
                                                                        .ring(px(2.0), theme().foreground)
                                                                        .absolute()
                                                                        .inset_0()
                                                                        .z(10)
                                                                        .rounded(px(2.0)),
                                                                ),
                                                        )
                                                },
                                            )
                                    }),
                            ),
                    )
                    .when(
                        working,
                        |parent| {
                            parent
                                .child(
                                    div()
                                        .look(
                                            Look::new()
                                                .bg(theme().card.opacity(0.6))
                                                .absolute()
                                                .inset_0()
                                                .flex()
                                                .items_center()
                                                .justify_center()
                                                .rounded(theme().radius_lg)
                                                .transition(Moves::OPACITY, 200, Curve::Default)
                                                .starting(|look| look.opacity(0.0)),
                                        )
                                        .child(Spinner::new().label("Redrawing the selected part")),
                                )
                        },
                    ),
            )
            .child(
                div()
                    .look(
                        Look::new()
                            .flex()
                            .flex_wrap()
                            .items_center()
                            .justify_between()
                            .gap_2(),
                    )
                    .child(div().look(hint_look()).child(mask_line_of(masked)))
                    .child(
                        Button::new()
                            .size(ButtonSize::Sm)
                            .variant(ButtonVariant::Ghost)
                            .disabled(!has_past)
                            .aria_pressed(original)
                            .on_click({
                                let original = original.clone();
                                let shows_original = shows_original.clone();
                                move |_| shows_original.set(!original)
                            })
                            .child(EyeIcon::new())
                            .map(|parent| {
                                if original {
                                    return parent.child("Show the edit");
                                }
                                parent.child("Show the original")
                            }),
                    ),
            )
            .child(
                div()
                    .look(Look::new().flex().flex_wrap().items_center().gap_2())
                    .child(
                        Segments::new()
                            .value(fill())
                            .segments(fill_segments())
                            .label("What to draw instead")
                            .on_value_change(move |next: String| fill.set(next)),
                    )
                    .child(
                        Button::new()
                            .look(Look::new().ml_auto())
                            .disabled(masked == 0 || working)
                            .focusable_when_disabled(true)
                            .on_click(move |_| {
                                shows_original.set(false);
                                is_working.set(true);
                            })
                            .child("Redraw selection"),
                    ),
            )
            .child(LiveRegion::new().message(notice()))
    }
}
