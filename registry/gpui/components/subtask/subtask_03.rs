use gpui::{FocusHandle, KeyDownEvent, MouseDownEvent, Role};
use ndekoui_gpui::control::{prevent_default, stop_propagation};
use ndekoui_gpui::html::{PointerEvent, WebKey};
use ndekoui_gpui::icons::{ChevronDownIcon, ChevronUpIcon, GripVerticalIcon};
use ndekoui_gpui::motion::{
    DragArea, DragAxis, DragDirection, DragOptions, LayoutSlide, Point, ReorderKeyAction,
    ReorderKeyPress, Transition, reorder_key_action, use_drag, use_drag_area, use_layout_slide,
};
use ndekoui_gpui::prelude::*;
use ndekoui_gpui::{control, html};

use super::parts::people::person_of;
use super::parts::subtask_data::{Subtask, first_subtasks, key_of};
use super::parts::subtask_parts::{PersonAvatar, StatusGlyph};

const FIRST_COUNT: usize = 5;

const ROW_TRANSITION: Transition = Transition::spring(0.3, 0.0);

const NO_TRANSITION: Transition = Transition::Instant;

fn step_button_look() -> Look {
    Look::new()
        .text_color(theme().muted_foreground)
        .flex()
        .size_6()
        .cursor_pointer()
        .items_center()
        .justify_center()
        .rounded(theme().radius_md)
        .hover(|look| {
            look.bg(theme().foreground.opacity(0.05))
                .text_color(theme().foreground)
        })
        .focus_visible(|look| look.ring(px(3.0), theme().ring.opacity(0.25)))
        .disabled(|look| look.pointer_events_none().opacity(0.3))
}

fn grip_button_look() -> Look {
    Look::new()
        .text_color(theme().muted_foreground)
        .flex()
        .h_7()
        .w_5()
        .flex_shrink_0()
        .cursor_grab()
        .items_center()
        .justify_center()
        .rounded(theme().radius_md)
        .hover(|look| {
            look.bg(theme().foreground.opacity(0.05))
                .text_color(theme().foreground)
        })
        .focus_visible(|look| look.ring(px(3.0), theme().ring.opacity(0.25)))
        .active(|look| look.cursor_grabbing())
}

fn row_look() -> Look {
    Look::new()
        .group("row")
        .bg(theme().card)
        .relative()
        .flex()
        .h_10()
        .items_center()
        .gap_2()
        .rounded(theme().radius_lg)
        .pl_1()
        .pr_1p5()
}

fn dragged_row_look() -> Look {
    Look::new().surface_raised().z(10)
}

const IS_RIGHT_TO_LEFT: bool = false;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Control {
    Grip,
    Up,
    Down,
}

#[derive(Clone, Debug, PartialEq, Eq)]
struct FocusTarget {
    id: String,
    control: Control,
}

fn row_transition_of(should_reduce_motion: bool) -> Transition {
    if should_reduce_motion {
        return NO_TRANSITION;
    }
    ROW_TRANSITION
}

fn moved(subtasks: &[Subtask], index: usize, target: usize) -> Vec<Subtask> {
    let mut next = subtasks.to_vec();
    let item = next.remove(index);
    next.insert(target, item);
    next
}

fn target_of(index: usize, step: isize, length: usize) -> Option<usize> {
    let target = index.checked_add_signed(step)?;
    let is_inside = target < length;
    is_inside.then_some(target)
}

fn step_of_key(key: &WebKey) -> isize {
    match key {
        WebKey::ArrowUp => -1,
        WebKey::ArrowDown => 1,
        _ => 0,
    }
}

fn index_of(subtasks: &[Subtask], id: &str) -> Option<usize> {
    subtasks.iter().position(|subtask| subtask.id == id)
}

fn order_of(subtasks: &[Subtask]) -> String {
    let ids: Vec<&str> = subtasks.iter().map(|subtask| subtask.id.as_str()).collect();
    ids.join(" ")
}

fn mouse_down_of(event: &PointerEvent) -> MouseDownEvent {
    let spot = event.client_coordinates();
    let position = gpui::point(px(spot.x as f32), px(spot.y as f32));
    MouseDownEvent {
        position,
        click_count: 1,
        ..MouseDownEvent::default()
    }
}

fn layer_look_of(offset: Point) -> Look {
    let is_away = offset != Point { x: 0.0, y: 0.0 };
    if is_away {
        return Look::new().z(1);
    }
    Look::new()
}

fn tab_stop_of(subtasks: &[Subtask], active: Option<&str>) -> Option<String> {
    let is_listed = |id: &&str| index_of(subtasks, id).is_some();
    let focused = active.filter(is_listed);
    let first = subtasks.first().map(|subtask| subtask.id.as_str());
    let stop = focused.or(first);
    stop.map(str::to_owned)
}

fn tab_index_of(is_tab_stop: bool) -> i32 {
    if is_tab_stop {
        return 0;
    }
    -1
}

fn dragged_look_of(is_dragging: bool) -> Look {
    if is_dragging {
        return dragged_row_look();
    }
    Look::new()
}

fn focused_control_of(control: Control, index: usize, total: usize) -> Control {
    let is_first = index == 0;
    let is_last = index + 1 == total;
    let is_up_disabled = control == Control::Up && is_first;
    let is_down_disabled = control == Control::Down && is_last;
    let is_disabled = is_up_disabled || is_down_disabled;
    if is_disabled {
        return Control::Grip;
    }
    control
}

struct ReorderRow {
    key: Key,
    subtask: Subtask,
    index: usize,
    total: usize,
    subtasks: Signal<Vec<Subtask>>,
    focus_target: Signal<Option<FocusTarget>>,
    active: Signal<Option<String>>,
    row_focus: Signal<Option<String>>,
    area: DragArea,
    slide: LayoutSlide,
    tab_stop: Option<String>,
    on_move: Callback<(String, isize, Control)>,
    on_reorder: Callback<(usize, usize)>,
}

component!(ReorderRow);

impl ReorderRow {
    #[track_caller]
    pub fn new(
        subtask: Subtask,
        subtasks: Signal<Vec<Subtask>>,
        focus_target: Signal<Option<FocusTarget>>,
        active: Signal<Option<String>>,
        row_focus: Signal<Option<String>>,
        area: DragArea,
        slide: LayoutSlide,
    ) -> Self {
        Self {
            key: Key::here(),
            subtask,
            index: 0,
            total: 0,
            subtasks,
            focus_target,
            active,
            row_focus,
            area,
            slide,
            tab_stop: None,
            on_move: Callback::new(|_| {}),
            on_reorder: Callback::new(|_| {}),
        }
    }

    pub fn index(mut self, index: usize) -> Self {
        self.index = index;
        self
    }

    pub fn total(mut self, total: usize) -> Self {
        self.total = total;
        self
    }

    pub fn tab_stop(mut self, tab_stop: impl Into<String>) -> Self {
        self.tab_stop = Some(tab_stop.into());
        self
    }

    pub fn on_move(mut self, on_move: impl Fn((String, isize, Control)) + 'static) -> Self {
        self.on_move = Callback::new(on_move);
        self
    }

    pub fn on_reorder(mut self, on_reorder: impl Fn((usize, usize)) + 'static) -> Self {
        self.on_reorder = Callback::new(on_reorder);
        self
    }
}

impl RenderOnce for ReorderRow {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            subtask,
            index,
            total,
            subtasks,
            focus_target,
            active,
            row_focus,
            area,
            slide,
            tab_stop,
            on_move,
            on_reorder,
            ..
        } = self;

        let drag = use_drag(
            window,
            cx,
            DragOptions {
                snaps_to_origin: true,
                listens: false,
                reorders: Some((area, index)),
                on_reorder: Some(on_reorder.clone()),
                ..DragOptions::new(Some(DragDirection::Y))
            },
        );
        let grip = use_signal(window, cx, || None::<FocusHandle>);
        let up = use_signal(window, cx, || None::<FocusHandle>);
        let down = use_signal(window, cx, || None::<FocusHandle>);
        let row = use_signal(window, cx, || None::<FocusHandle>);
        let grabbed_at = use_hook(window, cx, || CopyValue::new(None::<usize>));
        let is_moving = use_hook(window, cx, || CopyValue::new(false));
        let focused_id = subtask.id.clone();
        use_effect(window, cx, {
            let is_moving = is_moving.clone();
            let row = row.clone();
            let row_focus = row_focus.clone();
            move || {
                let Some(wanted) = row_focus() else {
                    return;
                };
                let is_this_row = wanted == focused_id;
                if !is_this_row {
                    return;
                }
                let Some(element) = row.peek().clone() else {
                    return;
                };
                spawn({
                    let is_moving = is_moving.clone();
                    async move {
                        control::focus(&element);
                        is_moving.set(false);
                    }
                });
            }
        });
        let row_id = subtask.id.clone();
        use_effect(window, cx, {
            let down = down.clone();
            let grip = grip.clone();
            let subtasks = subtasks.clone();
            let up = up.clone();
            move || {
                let all = subtasks.read();
                let Some(target) = focus_target() else {
                    return;
                };
                let is_this_row = target.id == row_id;
                if !is_this_row {
                    return;
                }
                let row_index = index_of(&all, &row_id).unwrap_or_default();
                let control = focused_control_of(target.control, row_index, all.len());
                let wanted = match control {
                    Control::Grip => grip,
                    Control::Up => up,
                    Control::Down => down,
                };
                let Some(button) = wanted.peek().clone() else {
                    return;
                };
                spawn(async move {
                    control::focus(&button);
                });
            }
        });
        let is_first = index == 0;
        let is_last = index + 1 == total;
        let position = index + 1;
        let title = subtask.title.clone();
        let grip_label = format!(
            "Reorder {title}, position {position} of {total}. Use the up and down arrow keys"
        );
        let up_label = format!("Move {title} up");
        let down_label = format!("Move {title} down");
        let look = cn([row_look(), dragged_look_of(drag.is_dragging())]);
        let assignee = subtask.assignee_id.map(person_of);
        let key_id = subtask.id.clone();
        let handle_row_key_down = {
            let grabbed_at = grabbed_at.clone();
            let is_moving = is_moving.clone();
            move |event: KeyDownEvent| {
                let key = html::key_of(&event).to_string();
                let modifiers = event.keystroke.modifiers;
                let is_alt = modifiers.alt;
                let is_control = modifiers.control;
                let is_meta = modifiers.platform;
                let has_modifier = is_alt || is_control || is_meta;
                let grabbed = *grabbed_at.peek();
                let press = ReorderKeyPress {
                    key: &key,
                    has_modifier,
                    is_repeat: event.is_held,
                    is_grabbed: grabbed.is_some(),
                    is_right_to_left: IS_RIGHT_TO_LEFT,
                };
                let action = reorder_key_action(press, DragAxis::Y, index, total);
                let move_row = |target: usize| {
                    is_moving.set(true);
                    on_reorder.call((index, target));
                    row_focus.set(Some(key_id.clone()));
                };
                match action {
                    ReorderKeyAction::Pass => return,
                    ReorderKeyAction::Hold => {}
                    ReorderKeyAction::Grab => grabbed_at.set(Some(index)),
                    ReorderKeyAction::Drop => grabbed_at.set(None),
                    ReorderKeyAction::Restore => {
                        grabbed_at.set(None);
                        let from = grabbed.unwrap_or(index);
                        let has_moved = from != index;
                        if has_moved {
                            move_row(from);
                        }
                    }
                    ReorderKeyAction::Move(target) => move_row(target),
                    ReorderKeyAction::Focus(target) => {
                        let all = subtasks.peek();
                        let neighbour = all.get(target);
                        let neighbour_id = neighbour.map(|item| item.id.clone());
                        row_focus.set(neighbour_id);
                    }
                }
                prevent_default();
            }
        };
        let row_slide = slide.item(&subtask.id).held(drag.is_dragging());
        let focus_id = subtask.id.clone();
        let is_tab_stop = tab_stop.as_deref() == Some(subtask.id.as_str());
        let grip_id = subtask.id.clone();
        let up_id = subtask.id.clone();
        let down_id = subtask.id.clone();
        html::tag()
            .look(cn([look, layer_look_of(drag.offset())]))
            .tabindex(tab_index_of(is_tab_stop))
            .on_mounted(move |event: FocusHandle| {
                row.set(Some(event));
            })
            .on_key_down(handle_row_key_down)
            .on_focus_in(move |_| active.set(Some(focus_id.clone())))
            .on_focus_out(move |_| {
                let is_held = *is_moving.peek();
                if is_held {
                    return;
                }
                grabbed_at.set(None);
            })
            .child(
                html::button()
                    .look(grip_button_look())
                    .on_mounted(move |event: FocusHandle| grip.set(Some(event)))
                    .on_pointer_down({
                        let drag = drag.clone();
                        move |event: PointerEvent| drag.start(&mouse_down_of(&event))
                    })
                    .on_key_down({
                        let on_move = on_move.clone();
                        move |event: KeyDownEvent| {
                            stop_propagation();
                            let key = html::key_of(&event);
                            let step = step_of_key(&key);
                            let is_other_key = step == 0;
                            if is_other_key {
                                return;
                            }
                            prevent_default();
                            on_move.call((grip_id.clone(), step, Control::Grip));
                        }
                    })
                    .aria_label(grip_label)
                    .child(GripVerticalIcon::new().look(Look::new().size_4())),
            )
            .child(StatusGlyph::new(subtask.status))
            .child(
                div()
                    .look(
                        Look::new()
                            .text_color(theme().muted_foreground)
                            .w_16()
                            .flex_shrink_0()
                            .text_xs()
                            .line_height(rems(1.0))
                            .tabular(),
                    )
                    .child(key_of(subtask.number)),
            )
            .child(
                div()
                    .look(
                        Look::new()
                            .min_w_0()
                            .flex_1()
                            .truncate()
                            .text_size(px(13.0)),
                    )
                    .child(title),
            )
            .child(
                div()
                    .look(
                        Look::new()
                            .flex()
                            .flex_shrink_0()
                            .items_center()
                            .opacity(0.0)
                            .transition(Moves::OPACITY, 150, Curve::Default)
                            .group_focus_within("row", |look| look.opacity(1.0))
                            .group_hover("row", |look| look.opacity(1.0)),
                    )
                    .child(
                        html::button()
                            .look(step_button_look())
                            .on_mounted(move |event: FocusHandle| up.set(Some(event)))
                            .on_key_down(move |_: KeyDownEvent| stop_propagation())
                            .disabled(is_first)
                            .on_click({
                                let on_move = on_move.clone();
                                move |_| on_move.call((up_id.clone(), -1, Control::Up))
                            })
                            .aria_label(up_label)
                            .child(ChevronUpIcon::new().look(Look::new().size_3p5())),
                    )
                    .child(
                        html::button()
                            .look(step_button_look())
                            .on_mounted(move |event: FocusHandle| down.set(Some(event)))
                            .on_key_down(move |_: KeyDownEvent| stop_propagation())
                            .disabled(is_last)
                            .on_click(move |_| on_move.call((down_id.clone(), 1, Control::Down)))
                            .aria_label(down_label)
                            .child(ChevronDownIcon::new().look(Look::new().size_3p5())),
                    ),
            )
            .when_some(assignee, |parent, person| {
                parent.child(PersonAvatar::new(person))
            })
            .carried(drag)
            .carried(row_slide)
    }
}

pub struct Subtask03 {
    key: Key,
}

component!(Subtask03);
ndekoui_gpui::default_new!(Subtask03);

#[allow(dead_code)]
impl Subtask03 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for Subtask03 {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let should_reduce_motion = use_prefers_reduced_motion(window, cx);
        let subtasks = use_signal(window, cx, || first_subtasks(FIRST_COUNT));
        let announcement = use_signal(window, cx, String::new);
        let focus_target = use_signal(window, cx, || None::<FocusTarget>);
        let active = use_signal(window, cx, || None::<String>);
        let row_focus = use_signal(window, cx, || None::<String>);
        let slide = use_layout_slide(window, cx);
        let area = use_drag_area(window, cx);
        let reduce = should_reduce_motion();
        let transition = row_transition_of(reduce);
        let order = order_of(&subtasks.read());
        slide.follow(&order, &transition, reduce);
        let reorder = use_callback(window, cx, {
            let subtasks = subtasks.clone();
            move |(index, target): (usize, usize)| {
                let next = moved(&subtasks.peek(), index, target);
                subtasks.set(next);
            }
        });
        let move_by_step = use_callback(window, cx, {
            let announcement = announcement.clone();
            let focus_target = focus_target.clone();
            let reorder = reorder.clone();
            let subtasks = subtasks.clone();
            move |(id, step, control): (String, isize, Control)| {
                let found = index_of(&subtasks.peek(), &id);
                let Some(index) = found else {
                    return;
                };
                let length = subtasks.peek().len();
                let Some(target) = target_of(index, step, length) else {
                    return;
                };
                let title = subtasks.peek()[index].title.clone();
                reorder.call((index, target));
                let position = target + 1;
                focus_target.set(Some(FocusTarget { id, control }));
                announcement.set(format!("{title} moved to position {position} of {length}"));
            }
        });
        let rows = subtasks();
        let total = rows.len();
        let focused = active();
        let tab_stop = tab_stop_of(&rows, focused.as_deref());
        div()
            .look(Look::new().w_full().max_w(rems(28.0)))
            .role(Role::Region)
            .aria_label("Sub-tasks in order")
            .child(
                div()
                    .look(
                        Look::new()
                            .flex()
                            .items_baseline()
                            .justify_between()
                            .gap_3()
                            .px_2(),
                    )
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .text_sm()
                                    .line_height(rems(1.25))
                                    .font_weight(FontWeight::MEDIUM),
                            )
                            .child("Sub-tasks"),
                    )
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .text_color(theme().muted_foreground)
                                    .text_xs()
                                    .line_height(rems(1.0)),
                            )
                            .child("Drag the handle or use its arrow keys"),
                    ),
            )
            .child(
                div()
                    .look(Look::new().mt_2().flex().flex_col().gap_0p5())
                    .role(Role::List)
                    .children(rows.into_iter().enumerate().map(|(index, subtask)| {
                        ReorderRow::new(
                            subtask.clone(),
                            subtasks,
                            focus_target,
                            active,
                            row_focus,
                            area,
                            slide,
                        )
                        .key(subtask.id.clone())
                        .index(index)
                        .total(total)
                        .when_some(tab_stop.clone(), |parent, tab_stop| {
                            parent.tab_stop(tab_stop)
                        })
                        .on_move({
                            let move_by_step = move_by_step.clone();
                            move |event| move_by_step.call(event)
                        })
                        .on_reorder({
                            let reorder = reorder.clone();
                            move |event| reorder.call(event)
                        })
                    }))
                    .carried(area),
            )
            .child(
                div()
                    .look(Look::new().sr_only())
                    .child(announcement.to_string()),
            )
    }
}
