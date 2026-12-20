use dioxus::prelude::*;
use ndekoui_dioxus::cn;
use ndekoui_dioxus::icons::{ArrowLeftToLineIcon, ArrowRightToLineIcon, EllipsisIcon, PinOffIcon};
use ndekoui_dioxus::motion::{
    CubicBezier, PresenceMotion, PresenceRow, Target, Transition, use_row_presence, use_swap,
};
use ndekoui_dioxus::position::Align;
use ndekoui_dioxus::use_prefers_reduced_motion;

use crate::components::button::{Button, ButtonSize, ButtonVariant, button_variants};
use crate::components::dropdown_menu::{
    DropdownMenu, DropdownMenuContent, DropdownMenuItem, DropdownMenuTrigger,
};
use crate::components::table::{Table, TableBody, TableCell, TableHead, TableHeader, TableRow};

use self::parts::employees::{
    DEFAULT_COLUMN_SIZE, EMPLOYEE_COLUMNS, EMPLOYEES, EmployeeColumn, align_class_of,
    employee_cell, label_of,
};
use self::parts::resize_handle::ResizeHandle;

const SEPARATE_ROW_LINES: &str = "table-fixed border-separate border-spacing-0 [&_tr]:border-0 [&_th]:hairline-b [&_tr:not(:last-child)_td]:hairline-b [&_td]:border-border [&_th]:border-border";

const PINNED_CELL: &str = "data-pinned:bg-card/90 data-pinned:backdrop-blur-xs [&[data-pinned=left][data-last-col=left]]:hairline-r [&[data-pinned=right][data-last-col=right]]:hairline-l";

const HEAD_CLASS: &str = "relative truncate last:[&>div:last-child]:hidden";

const CONTROL_CLASS: &str = "text-muted-foreground hover:text-foreground";

const SWAP_TRANSITION: Transition = Transition::tween(0.15, CubicBezier::new(0.2, 0.0, 0.0, 1.0));

const SWAP_VARIANTS: PresenceMotion = PresenceMotion {
    initial: Target {
        opacity: Some(0.0),
        scale: Some(0.6),
        blur: Some(2.0),
        ..Target::NONE
    },
    animate: Target {
        opacity: Some(1.0),
        scale: Some(1.0),
        blur: Some(0.0),
        ..Target::NONE
    },
    exit: Target {
        opacity: Some(0.0),
        scale: Some(0.6),
        blur: Some(2.0),
        ..Target::NONE
    },
    transition: SWAP_TRANSITION,
    delay: 0.0,
    exit_transition: SWAP_TRANSITION,
    exit_delay: 0.0,
};

const FADE_VARIANTS: PresenceMotion = PresenceMotion {
    initial: Target {
        opacity: Some(0.0),
        ..Target::NONE
    },
    animate: Target {
        opacity: Some(1.0),
        ..Target::NONE
    },
    exit: Target {
        opacity: Some(0.0),
        ..Target::NONE
    },
    transition: SWAP_TRANSITION,
    delay: 0.0,
    exit_transition: SWAP_TRANSITION,
    exit_delay: 0.0,
};

/// The edge a pinned column sticks to.
#[derive(Clone, Copy, PartialEq, Eq)]
enum PinSide {
    Left,
    Right,
}

/// The pinned columns of each edge, in the order they were pinned.
#[derive(Clone, Default, PartialEq)]
struct Pinning {
    left: Vec<EmployeeColumn>,
    right: Vec<EmployeeColumn>,
}

type Sizes = [Signal<f64>; 10];

fn swap_variants_of(should_reduce_motion: bool) -> PresenceMotion {
    if should_reduce_motion {
        return FADE_VARIANTS;
    }
    SWAP_VARIANTS
}

fn size_of(sizes: &Sizes, column: EmployeeColumn) -> f64 {
    let index = column as usize;
    sizes[index]()
}

fn side_of(pinning: &Pinning, column: EmployeeColumn) -> Option<PinSide> {
    if pinning.left.contains(&column) {
        return Some(PinSide::Left);
    }
    if pinning.right.contains(&column) {
        return Some(PinSide::Right);
    }
    None
}

/// The pinning once `column` moved to `side`, or out of both edges.
fn pinned(pinning: &Pinning, column: EmployeeColumn, side: Option<PinSide>) -> Pinning {
    let mut left = pinning.left.clone();
    let mut right = pinning.right.clone();
    left.retain(|entry| *entry != column);
    right.retain(|entry| *entry != column);
    match side {
        Some(PinSide::Left) => left.push(column),
        Some(PinSide::Right) => right.push(column),
        None => {}
    }
    Pinning { left, right }
}

/// The columns as the table draws them: left pins, the rest, right pins.
fn ordered_columns(pinning: &Pinning) -> Vec<EmployeeColumn> {
    let mut columns = pinning.left.clone();
    for column in EMPLOYEE_COLUMNS {
        let is_pinned = side_of(pinning, column).is_some();
        if !is_pinned {
            columns.push(column);
        }
    }
    columns.extend(pinning.right.iter().copied());
    columns
}

fn pinned_attribute_of(side: Option<PinSide>) -> Option<&'static str> {
    match side {
        Some(PinSide::Left) => Some("left"),
        Some(PinSide::Right) => Some("right"),
        None => None,
    }
}

/// The edge a pinned column draws its line on: the last left pin, the
/// first right pin.
fn pin_edge_of(pinning: &Pinning, column: EmployeeColumn) -> Option<&'static str> {
    let is_last_left = pinning.left.last() == Some(&column);
    if is_last_left {
        return Some("left");
    }
    let is_first_right = pinning.right.first() == Some(&column);
    if is_first_right {
        return Some("right");
    }
    None
}

/// The widths of the left pins before `column`.
fn offset_from_left(pins: &[EmployeeColumn], column: EmployeeColumn, sizes: &Sizes) -> f64 {
    let mut offset = 0.0;
    for pin in pins {
        if *pin == column {
            break;
        }
        offset += size_of(sizes, *pin);
    }
    offset
}

/// The widths of the right pins after `column`.
fn offset_from_right(pins: &[EmployeeColumn], column: EmployeeColumn, sizes: &Sizes) -> f64 {
    let mut offset = 0.0;
    for pin in pins.iter().rev() {
        if *pin == column {
            break;
        }
        offset += size_of(sizes, *pin);
    }
    offset
}

fn pinning_style_of(pinning: &Pinning, column: EmployeeColumn, sizes: &Sizes) -> String {
    let width = size_of(sizes, column);
    match side_of(pinning, column) {
        Some(PinSide::Left) => {
            let left = offset_from_left(&pinning.left, column, sizes);
            format!("position:sticky;left:{left}px;width:{width}px;z-index:1")
        }
        Some(PinSide::Right) => {
            let right = offset_from_right(&pinning.right, column, sizes);
            format!("position:sticky;right:{right}px;width:{width}px;z-index:1")
        }
        None => format!("position:relative;width:{width}px;z-index:0"),
    }
}

fn control_key_of(side: Option<PinSide>) -> &'static str {
    if side.is_some() {
        return "pinned";
    }
    "unpinned"
}

/// The button that unpins a pinned column, or the menu that pins it.
fn pin_control(control: &str, column: EmployeeColumn, pinning: Signal<Pinning>) -> Element {
    let label = label_of(column);
    let mut pinning = pinning;
    let mut pin_to = move |side: Option<PinSide>| {
        pinning.with_mut(|current| *current = pinned(current, column, side));
    };
    if control == "pinned" {
        return rsx! {
            Button {
                variant: ButtonVariant::Ghost,
                size: ButtonSize::IconSm,
                onclick: move |_| pin_to(None),
                aria_label: "Unpin the {label} column",
                class: CONTROL_CLASS,
                PinOffIcon {}
            }
        };
    }
    let trigger_class = cn(&[
        &button_variants(ButtonVariant::Ghost, ButtonSize::IconSm),
        CONTROL_CLASS,
    ]);
    rsx! {
        DropdownMenu {
            DropdownMenuTrigger {
                class: trigger_class,
                aria_label: "Pin options for the {label} column",
                EllipsisIcon {}
            }
            DropdownMenuContent { align: Align::End,
                DropdownMenuItem { onclick: move |_| pin_to(Some(PinSide::Left)),
                    ArrowLeftToLineIcon {}
                    "Stick to left"
                }
                DropdownMenuItem { onclick: move |_| pin_to(Some(PinSide::Right)),
                    ArrowRightToLineIcon {}
                    "Stick to right"
                }
            }
        }
    }
}

/// The pin control of a column head, swapped as the column is pinned or
/// unpinned.
#[component]
fn SwappingPinControl(column: EmployeeColumn, pinning: Signal<Pinning>) -> Element {
    let should_reduce_motion = use_prefers_reduced_motion();
    let variants = swap_variants_of(should_reduce_motion());
    let side = side_of(&pinning.read(), column);
    let key = control_key_of(side);
    let swap = use_swap(&key, |key: &&'static str| *key);
    let swap_rows = swap.rows();
    rsx! {
        span { class: "relative -me-1 inline-flex shrink-0",
            for row in swap_rows {
                ControlRow {
                    key: "{row.key}",
                    control: row.item,
                    presence: row.presence,
                    motion: variants,
                    column,
                    pinning,
                }
            }
        }
    }
}

/// One control of the swap, entering and leaving its place.
#[component]
fn ControlRow(
    control: &'static str,
    presence: PresenceRow,
    motion: PresenceMotion,
    column: EmployeeColumn,
    pinning: Signal<Pinning>,
) -> Element {
    let presence = use_row_presence(presence, motion);
    rsx! {
        span {
            class: "inline-flex",
            style: presence.style(),
            "data-ndekoui-pop": presence.pop_id(),
            "data-ndekoui-presence": presence.mark(),
            onmounted: move |event| presence.on_mounted(event),
            {pin_control(control, column, pinning)}
        }
    }
}

/// The head of a column: its label, its pin control and its resize edge.
#[component]
fn PinnableHead(column: EmployeeColumn, pinning: Signal<Pinning>, sizes: Sizes) -> Element {
    let index = column as usize;
    let size = sizes[index];
    let current = pinning();
    let style = pinning_style_of(&current, column, &sizes);
    let side = side_of(&current, column);
    let edge = pin_edge_of(&current, column);
    let head_class = cn(&[HEAD_CLASS, PINNED_CELL]);
    rsx! {
        TableHead {
            colspan: "1",
            style,
            "data-pinned": pinned_attribute_of(side),
            "data-last-col": edge,
            class: head_class,
            div { class: "flex items-center justify-between gap-2",
                span { class: "truncate", {label_of(column)} }
                SwappingPinControl { column, pinning }
            }
            ResizeHandle { size, default_size: DEFAULT_COLUMN_SIZE }
        }
    }
}

/// Stick a column to the left or right edge while the rest scrolls.
#[component]
pub fn Table15() -> Element {
    let pinning = use_signal(Pinning::default);
    let sizes: Sizes = EMPLOYEE_COLUMNS.map(|_| use_signal(|| DEFAULT_COLUMN_SIZE));
    let mut total = 0.0;
    for size in sizes {
        total += size();
    }
    let table_width = format!("width:{total}px");
    let current = pinning();
    let columns = ordered_columns(&current);
    rsx! {
        div { class: "w-full",
            Table { class: SEPARATE_ROW_LINES, style: table_width,
                TableHeader {
                    TableRow { class: "hover:bg-transparent",
                        for column in columns.clone() {
                            PinnableHead {
                                key: "{label_of(column)}",
                                column,
                                pinning,
                                sizes,
                            }
                        }
                    }
                }
                TableBody {
                    for employee in EMPLOYEES.iter() {
                        TableRow { key: "{employee.email}",
                            for column in columns.clone() {
                                TableCell {
                                    key: "{label_of(column)}",
                                    style: pinning_style_of(&current, column, &sizes),
                                    "data-pinned": pinned_attribute_of(side_of(&current, column)),
                                    "data-last-col": pin_edge_of(&current, column),
                                    class: cn(&["truncate", PINNED_CELL, align_class_of(column)]),
                                    {employee_cell(employee, column)}
                                }
                            }
                        }
                    }
                }
            }
        }
    }
}

/// The parts this component shares with others of its category.
pub mod parts;
