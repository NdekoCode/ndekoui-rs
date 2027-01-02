use ndekoui_gpui::icons::{ArrowLeftToLineIcon, ArrowRightToLineIcon, EllipsisIcon, PinOffIcon};
use ndekoui_gpui::motion::{
    CubicBezier, PresenceMotion, PresenceRow, Target, Transition, use_row_presence, use_swap,
};
use ndekoui_gpui::position::Align;
use ndekoui_gpui::prelude::*;

use crate::components::ui::button::{Button, ButtonSize, ButtonVariant, button_variants};
use crate::components::ui::dropdown_menu::{
    DropdownMenu, DropdownMenuContent, DropdownMenuItem, DropdownMenuTrigger,
};
use crate::components::ui::table::{Table, TableBody, TableCell, TableHead, TableHeader, TableRow};

use super::parts::employees::{
    DEFAULT_COLUMN_SIZE, EMPLOYEE_COLUMNS, EMPLOYEES, EmployeeColumn, align_look_of, employee_cell,
    label_of,
};
use super::parts::resize_handle::ResizeHandle;

fn separate_row_lines_look() -> Look {
    Look::new()
        .descendants("tr", |look| {
            look.border_0()
                .not_last(|look| look.descendants("td", |look| look.hairline_b()))
        })
        .descendants("th", |look| look.hairline_b().border_color(theme().border))
        .descendants("td", |look| look.border_color(theme().border))
}

fn pinned_cell_look() -> Look {
    Look::new()
        .when_data("pinned", |look| {
            look.bg(theme().card.opacity(0.9)).backdrop_blur(px(4.0))
        })
        .when_data("pinned=left", |look| {
            look.when_data("last-col=left", |look| look.hairline_r())
        })
        .when_data("pinned=right", |look| {
            look.when_data("last-col=right", |look| look.hairline_l())
        })
}

fn head_look() -> Look {
    Look::new()
        .relative()
        .truncate()
        .last(|look| look.descendants("div", |look| look.last(|look| look.hidden())))
}

fn control_look() -> Look {
    Look::new()
        .text_color(theme().muted_foreground)
        .hover(|look| look.text_color(theme().foreground))
}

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

#[derive(Clone, Copy, PartialEq, Eq)]
enum PinSide {
    Left,
    Right,
}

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

fn pinning_style_of(pinning: &Pinning, column: EmployeeColumn, sizes: &Sizes) -> Look {
    let width = size_of(sizes, column);
    match side_of(pinning, column) {
        Some(PinSide::Left) => {
            let left = offset_from_left(&pinning.left, column, sizes);
            Look::new()
                .sticky()
                .left(px(left as f32))
                .right_auto()
                .w(px(width as f32))
                .z(1)
        }
        Some(PinSide::Right) => {
            let right = offset_from_right(&pinning.right, column, sizes);
            Look::new()
                .sticky()
                .left_auto()
                .right(px(right as f32))
                .w(px(width as f32))
                .z(1)
        }
        None => Look::new()
            .relative()
            .left_auto()
            .right_auto()
            .w(px(width as f32))
            .z(0),
    }
}

fn control_key_of(side: Option<PinSide>) -> &'static str {
    if side.is_some() {
        return "pinned";
    }
    "unpinned"
}

fn pin_control(control: &str, column: EmployeeColumn, pinning: Signal<Pinning>) -> AnyElement {
    let label = label_of(column);
    let pinning = pinning;
    let pin_to = move |side: Option<PinSide>| {
        pinning.with_mut(|current| *current = pinned(current, column, side));
    };
    if control == "pinned" {
        return Button::new()
            .look(control_look())
            .variant(ButtonVariant::Ghost)
            .size(ButtonSize::IconSm)
            .on_click(move |_| pin_to(None))
            .aria_label(format!("Unpin the {label} column"))
            .child(PinOffIcon::new())
            .into_any_element();
    }
    let trigger_look = cn([
        button_variants(ButtonVariant::Ghost, ButtonSize::IconSm),
        control_look(),
    ]);
    DropdownMenu::new()
        .child(
            DropdownMenuTrigger::new()
                .look(trigger_look)
                .aria_label(format!("Pin options for the {label} column"))
                .child(EllipsisIcon::new()),
        )
        .child(
            DropdownMenuContent::new()
                .align(Align::End)
                .child(
                    DropdownMenuItem::new()
                        .on_click({
                            let pin_to = pin_to.clone();
                            move |_| pin_to(Some(PinSide::Left))
                        })
                        .child(ArrowLeftToLineIcon::new())
                        .child("Stick to left"),
                )
                .child(
                    DropdownMenuItem::new()
                        .on_click(move |_| pin_to(Some(PinSide::Right)))
                        .child(ArrowRightToLineIcon::new())
                        .child("Stick to right"),
                ),
        )
        .into_any_element()
}

struct SwappingPinControl {
    key: Key,
    column: EmployeeColumn,
    pinning: Signal<Pinning>,
}

component!(SwappingPinControl);

impl SwappingPinControl {
    #[track_caller]
    pub fn new(column: EmployeeColumn, pinning: Signal<Pinning>) -> Self {
        Self {
            key: Key::here(),
            column,
            pinning,
        }
    }
}

impl RenderOnce for SwappingPinControl {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            column, pinning, ..
        } = self;

        let should_reduce_motion = use_prefers_reduced_motion(window, cx);
        let variants = swap_variants_of(should_reduce_motion());
        let side = side_of(&pinning.read(), column);
        let key = control_key_of(side);
        let swap = use_swap(window, cx, &key, |key: &&'static str| *key);
        let swap_rows = swap.rows();
        div()
            .look(Look::new().relative().mr_neg_1().flex().flex_shrink_0())
            .children(swap_rows.into_iter().map(|row| {
                ControlRow::new(row.presence, variants, column, pinning)
                    .key(row.key)
                    .control(row.item)
            }))
    }
}

struct ControlRow {
    key: Key,
    control: &'static str,
    presence: PresenceRow,
    motion: PresenceMotion,
    column: EmployeeColumn,
    pinning: Signal<Pinning>,
}

component!(ControlRow);

impl ControlRow {
    #[track_caller]
    pub fn new(
        presence: PresenceRow,
        motion: PresenceMotion,
        column: EmployeeColumn,
        pinning: Signal<Pinning>,
    ) -> Self {
        Self {
            key: Key::here(),
            control: "",
            presence,
            motion,
            column,
            pinning,
        }
    }

    pub fn control(mut self, control: &'static str) -> Self {
        self.control = control;
        self
    }
}

impl RenderOnce for ControlRow {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            control,
            presence,
            motion,
            column,
            pinning,
            ..
        } = self;

        let presence = use_row_presence(window, cx, presence, motion);
        div()
            .look(cn([Look::new().flex(), presence.look()]))
            .child(pin_control(control, column, pinning))
            .carried(presence)
    }
}

struct PinnableHead {
    key: Key,
    column: EmployeeColumn,
    pinning: Signal<Pinning>,
    sizes: Sizes,
}

component!(PinnableHead);

impl PinnableHead {
    #[track_caller]
    pub fn new(column: EmployeeColumn, pinning: Signal<Pinning>, sizes: Sizes) -> Self {
        Self {
            key: Key::here(),
            column,
            pinning,
            sizes,
        }
    }
}

impl RenderOnce for PinnableHead {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self {
            column,
            pinning,
            sizes,
            ..
        } = self;

        let index = column as usize;
        let size = sizes[index];
        let current = pinning();
        let style = pinning_style_of(&current, column, &sizes);
        let side = side_of(&current, column);
        let own_head_look = cn([head_look(), pinned_cell_look()]);
        TableHead::new()
            .look(cn([style, own_head_look]))
            .colspan(1)
            .data("pinned", pinned_attribute_of(side).is_some())
            .data("pinned=true", pinned_attribute_of(side).is_some())
            .child(
                div()
                    .look(Look::new().flex().items_center().justify_between().gap_2())
                    .child(div().look(Look::new().truncate()).child(label_of(column)))
                    .child(SwappingPinControl::new(column, pinning)),
            )
            .child(ResizeHandle::new(size).default_size(DEFAULT_COLUMN_SIZE))
    }
}

pub struct Table15 {
    key: Key,
}

component!(Table15);
ndekoui_gpui::default_new!(Table15);

#[allow(dead_code)]
impl Table15 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for Table15 {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let pinning = use_signal(window, cx, Pinning::default);
        let sizes: Sizes = EMPLOYEE_COLUMNS.map(|_| use_signal(window, cx, || DEFAULT_COLUMN_SIZE));
        let mut total = 0.0;
        for size in sizes {
            total += size();
        }
        let table_width = Look::new().w(px(total as f32));
        let current = pinning();
        let columns = ordered_columns(&current);
        div().look(Look::new().w_full()).child(
            Table::new()
                .data("table-fixed", true)
                .look(cn([separate_row_lines_look(), table_width]))
                .child(
                    TableHeader::new().child(
                        TableRow::new()
                            .look(Look::new().hover(|look| look.bg(transparent_black())))
                            .children(columns.clone().into_iter().map(|column| {
                                PinnableHead::new(column, pinning, sizes).key(label_of(column))
                            })),
                    ),
                )
                .child(TableBody::new().children(EMPLOYEES.iter().map(|employee| {
                    TableRow::new()
                        .key(employee.email)
                        .children(columns.clone().into_iter().map(|column| {
                            TableCell::new()
                                .key(label_of(column))
                                .look(cn([
                                    pinning_style_of(&current, column, &sizes),
                                    cn([
                                        Look::new().truncate(),
                                        pinned_cell_look(),
                                        align_look_of(column),
                                    ]),
                                ]))
                                .data(
                                    "pinned",
                                    pinned_attribute_of(side_of(&current, column)).is_some(),
                                )
                                .data(
                                    "pinned=true",
                                    pinned_attribute_of(side_of(&current, column)).is_some(),
                                )
                                .child(employee_cell(employee, column))
                        }))
                }))),
        )
    }
}
