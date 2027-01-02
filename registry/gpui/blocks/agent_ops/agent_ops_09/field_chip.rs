use ndekoui_gpui::dnd::use_draggable;
use ndekoui_gpui::html;
use ndekoui_gpui::icons::{ChevronDownIcon, HashIcon, XIcon};
use ndekoui_gpui::motion::{TravelGroup, use_position_travel};
use ndekoui_gpui::prelude::*;

use crate::components::lib::motion_presets::spring_of;
use crate::components::ui::dropdown_menu::{
    DropdownMenu, DropdownMenuCheckboxItem, DropdownMenuContent, DropdownMenuItem,
    DropdownMenuLabel, DropdownMenuRadioGroup, DropdownMenuRadioItem, DropdownMenuSeparator,
    DropdownMenuTrigger,
};

use super::data::{DimensionId, FieldId, MeasureId, dimension_values_of};
use super::pivot::{
    AGGREGATIONS, Aggregation, ValueSpec, WELL_IDS, WellId, Wells, can_accept, well_of,
};
use super::session::PivotAction;

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum ChipOrigin {
    List,
    Well,
}

impl ChipOrigin {
    fn key(self) -> &'static str {
        match self {
            Self::List => "list",
            Self::Well => "well",
        }
    }

    fn surface(self) -> Look {
        match self {
            Self::List => Look::new()
                .bg(theme().card)
                .ring(theme().hairline, theme().foreground.opacity(0.12))
                .text_color(theme().foreground)
                .shadow_css(&[
                    BoxShadow::new(px(0.0), px(1.0), black().opacity(0.05)).blur_radius(px(2.0))
                ])
                .dark(|look| {
                    look.bg(theme().foreground.opacity(0.04))
                        .ring_color(theme().foreground.opacity(0.15))
                }),
            Self::Well => Look::new().chip_3d(theme().primary),
        }
    }
}

pub fn chip_shape_look() -> Look {
    Look::new()
        .flex()
        .h_7()
        .max_w_full()
        .items_center()
        .gap_1()
        .rounded(theme().radius_md)
        .pl_2()
        .text_xs()
        .line_height(rems(1.0))
        .font_weight(FontWeight::MEDIUM)
        .whitespace_nowrap()
}

fn chip_button_look() -> Look {
    Look::new()
        .flex()
        .size_6()
        .flex_shrink_0()
        .cursor_pointer()
        .items_center()
        .justify_center()
        .rounded(theme().radius_sm)
        .opacity(0.7)
        .transition(Moves::OPACITY | Moves::COLORS, 150, Curve::Default)
        .hover(|look| look.bg(theme().foreground.opacity(0.08)).opacity(1.0))
        .focus_visible(|look| look.ring(px(3.0), theme().ring.opacity(0.25)).opacity(1.0))
}

fn chip_grip_look() -> Look {
    Look::new()
        .cursor_grab()
        .transition(
            Moves::MOVE | Moves::OPACITY | Moves::COLORS,
            150,
            Curve::Default,
        )
        .select_none()
        .active(|look| look.cursor_grabbing())
}

fn pressed_of(is_pressed: bool) -> Look {
    if is_pressed {
        return Look::new().scale(0.94).bg(theme().foreground.opacity(0.07));
    }
    Look::new()
}

fn dragging_of(is_dragging: bool) -> Look {
    if is_dragging {
        return Look::new().opacity(0.4);
    }
    Look::new()
}

fn move_word_of(is_placed: bool) -> &'static str {
    if is_placed {
        return "Move to";
    }
    "Add to"
}

fn is_target(well: WellId, field: FieldId, current: Option<WellId>) -> bool {
    let is_open = can_accept(well, field);
    let is_elsewhere = Some(well) != current;
    is_open && is_elsewhere
}

fn targets_of(field: FieldId, current: Option<WellId>) -> Vec<WellId> {
    let targets = WELL_IDS
        .into_iter()
        .filter(|well| is_target(*well, field, current));
    targets.collect()
}

fn value_spec_of(wells: &Wells, field: FieldId) -> Option<ValueSpec> {
    let found = wells
        .values
        .iter()
        .find(|value| FieldId::Measure(value.measure) == field);
    found.copied()
}

fn filtered_dimension_of(wells: &Wells, field: FieldId) -> Option<DimensionId> {
    let found = wells
        .filters
        .iter()
        .find(|entry| FieldId::Dimension(entry.field) == field);
    found.map(|entry| entry.field)
}

fn aggregation_named(value: &str) -> Option<Aggregation> {
    AGGREGATIONS
        .into_iter()
        .find(|candidate| candidate.value() == value)
}

fn is_kept_in(wells: &Wells, dimension: DimensionId, value: &str) -> bool {
    let filter = wells.filters.iter().find(|entry| entry.field == dimension);
    filter.is_some_and(|filter| filter.values.contains(&value))
}

fn aggregated_of(measure: MeasureId, next: &str) -> Option<PivotAction> {
    let aggregation = aggregation_named(next)?;
    Some(PivotAction::Aggregated {
        measure,
        aggregation,
    })
}

struct ChipMenu {
    key: Key,
    field: FieldId,
    wells: Wells,
    on_action: EventHandler<PivotAction>,
}

component!(ChipMenu);

impl ChipMenu {
    #[track_caller]
    pub fn new(field: FieldId, wells: Wells) -> Self {
        Self {
            key: Key::here(),
            field,
            wells,
            on_action: Callback::new(|_| {}),
        }
    }

    pub fn on_action(mut self, on_action: impl Fn(PivotAction) + 'static) -> Self {
        self.on_action = Callback::new(on_action);
        self
    }
}

impl RenderOnce for ChipMenu {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self {
            field,
            wells,
            on_action,
            ..
        } = self;

        let current = well_of(&wells, field);
        let move_word = move_word_of(current.is_some());
        let targets = targets_of(field, current);
        let value_spec = value_spec_of(&wells, field);
        let dimension = filtered_dimension_of(&wells, field);

        DropdownMenuContent::new()
            .look(Look::new().min_w(rems(11.0)))
            .children(targets.into_iter().map(|well| {
                DropdownMenuItem::new()
                    .key(well.key())
                    .on_click({
                        let field = field.clone();
                        let on_action = on_action.clone();
                        let well = well.clone();
                        move |_| {
                            on_action.call(PivotAction::Placed {
                                field,
                                well,
                                is_drop: false,
                            })
                        }
                    })
                    .child(format!("{move_word} {}", well.label()))
            }))
            .when_some(value_spec, |parent, spec| {
                parent
                    .child(DropdownMenuSeparator::new())
                    .child(DropdownMenuLabel::new().child("Summarise by"))
                    .child(
                        DropdownMenuRadioGroup::new()
                            .value(spec.aggregation.value())
                            .on_value_change({
                                let on_action = on_action.clone();
                                move |next: String| {
                                    let Some(action) = aggregated_of(spec.measure, &next) else {
                                        return;
                                    };
                                    on_action.call(action);
                                }
                            })
                            .children(AGGREGATIONS.into_iter().map(|aggregation| {
                                DropdownMenuRadioItem::new()
                                    .key(aggregation.value())
                                    .value(aggregation.value())
                                    .child(aggregation.word())
                            })),
                    )
            })
            .when_some(dimension, |parent, dimension| {
                parent
                    .child(DropdownMenuSeparator::new())
                    .child(DropdownMenuLabel::new().child("Keep"))
                    .children(dimension_values_of(dimension).iter().copied().map(|value| {
                        DropdownMenuCheckboxItem::new()
                            .key(value)
                            .checked(is_kept_in(&wells, dimension, value))
                            .on_checked_change({
                                let dimension = dimension.clone();
                                let on_action = on_action.clone();
                                let value = value;
                                move |_: bool| {
                                    on_action.call(PivotAction::FilterValue {
                                        field: dimension,
                                        value,
                                    })
                                }
                            })
                            .child(value)
                    }))
            })
            .when_some(current, |parent, current| {
                parent.child(DropdownMenuSeparator::new()).child(
                    DropdownMenuItem::new()
                        .on_click(move |_| on_action.call(PivotAction::Removed(field)))
                        .child(format!("Remove from {}", current.label())),
                )
            })
    }
}

pub struct FieldChip {
    key: Key,
    field: FieldId,
    origin: ChipOrigin,
    label: String,
    wells: Wells,
    layout_id: String,
    group: TravelGroup,
    is_pressed: bool,
    on_action: EventHandler<PivotAction>,
}

component!(FieldChip);

#[allow(dead_code)]
impl FieldChip {
    #[track_caller]
    pub fn new(field: FieldId, origin: ChipOrigin, wells: Wells, group: TravelGroup) -> Self {
        Self {
            key: Key::here(),
            field,
            origin,
            label: String::new(),
            wells,
            layout_id: String::new(),
            group,
            is_pressed: false,
            on_action: Callback::new(|_| {}),
        }
    }

    pub fn label(mut self, label: impl Into<String>) -> Self {
        self.label = label.into();
        self
    }

    pub fn layout_id(mut self, layout_id: impl Into<String>) -> Self {
        self.layout_id = layout_id.into();
        self
    }

    pub fn is_pressed(mut self, is_pressed: bool) -> Self {
        self.is_pressed = is_pressed;
        self
    }

    pub fn on_action(mut self, on_action: impl Fn(PivotAction) + 'static) -> Self {
        self.on_action = Callback::new(on_action);
        self
    }
}

impl RenderOnce for FieldChip {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            field,
            origin,
            label,
            wells,
            layout_id,
            group,
            is_pressed,
            on_action,
            ..
        } = self;

        let drag_id = format!("{}:{}", origin.key(), field.key());
        let drag = use_draggable(window, cx, drag_id);
        let should_reduce_motion = use_prefers_reduced_motion(window, cx);
        let transition = spring_of(should_reduce_motion());
        let travel = group.part(&layout_id);
        let moved = use_position_travel(window, cx, travel, transition);
        let is_in_well = origin == ChipOrigin::Well;
        let is_measure_field = field.is_measure();
        let dragging = dragging_of(drag.is_dragging());
        let pressed = pressed_of(is_pressed);
        let chip_look = cn([
            chip_shape_look(),
            origin.surface(),
            chip_grip_look(),
            dragging,
            pressed,
        ]);
        let menu_label = format!("{label}: where it goes");
        let remove_label = format!("Remove {label}");
        let remove_look = cn([chip_button_look(), Look::new().ml_neg_1()]);

        div()
            .look(Look::new().flex().max_w_full())
            .child(
                div()
                    .look(chip_look)
                    .when(is_measure_field, |parent| {
                        parent.child(
                            HashIcon::new().look(Look::new().size_3().flex_shrink_0().opacity(0.6)),
                        )
                    })
                    .child(div().look(Look::new().min_w_0().truncate()).child(label))
                    .child(
                        DropdownMenu::new()
                            .child(
                                DropdownMenuTrigger::new()
                                    .look(chip_button_look())
                                    .data(format!("chip-menu={}", field.key()), true)
                                    .aria_label(menu_label)
                                    .child(ChevronDownIcon::new().look(Look::new().size_3p5())),
                            )
                            .child(ChipMenu::new(field, wells).on_action({
                                let on_action = on_action.clone();
                                move |event| on_action.call(event)
                            })),
                    )
                    .when(is_in_well, |parent| {
                        parent.child(
                            html::button()
                                .look(remove_look)
                                .aria_label(remove_label)
                                .on_click(move |_| on_action.call(PivotAction::Removed(field)))
                                .child(XIcon::new().look(Look::new().size_3p5())),
                        )
                    })
                    .when(!is_in_well, |parent| {
                        parent.child(div().look(Look::new().w_0p5()).data("aria-hidden", true))
                    })
                    .carried(drag.handle())
                    .carried(drag),
            )
            .carried(moved)
    }
}
