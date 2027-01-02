use std::collections::{HashMap, HashSet};

use gpui::{Empty, FocusHandle, KeyDownEvent, Role};
use ndekoui_gpui::control::prevent_default;
use ndekoui_gpui::css::css_color;
use ndekoui_gpui::dnd::{
    SortTransition, SortableContext, SortingStrategy, use_droppable, use_sortable,
};
use ndekoui_gpui::html::WebKey;
use ndekoui_gpui::icons::{Icon, PlusIcon};
use ndekoui_gpui::motion::{Length, PresenceMotion, Target, use_presence};
use ndekoui_gpui::page::{ScrollBehavior, ScrollLogicalPosition, ScrollToOptions};
use ndekoui_gpui::prelude::*;
use ndekoui_gpui::text_field::FormEvent;
use ndekoui_gpui::{control, html, page};

use crate::components::core::motion_number::MotionNumber;
use crate::components::lib::motion_presets::FADE;
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::components::ui::input::Input;

use super::board_model::{BoardCard, LaneId, lane_meta_of};
use super::card_parts::{TaskCardBody, card_surface_look, format_duration, tracked_card_look};

const SORT_TRANSITION: SortTransition = SortTransition {
    duration_ms: 220,
    easing: "cubic-bezier(0.23, 1, 0.32, 1)",
};

const CARD_HIDDEN: Target = Target {
    height: Some(Length::Px(0.0)),
    opacity: Some(0.0),
    css: &[("overflow", "hidden")],
    ..Target::NONE
};

const CARD_PRESENCE: PresenceMotion = PresenceMotion {
    initial: CARD_HIDDEN,
    animate: Target {
        height: Some(Length::Auto),
        opacity: Some(1.0),
        rest_css: &[("overflow", "visible")],
        ..Target::NONE
    },
    exit: CARD_HIDDEN,
    transition: FADE,
    delay: 0.0,
    exit_transition: FADE,
    exit_delay: 0.0,
};

const CARD_FADE: PresenceMotion = PresenceMotion {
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
    transition: FADE,
    delay: 0.0,
    exit_transition: FADE,
    exit_delay: 0.0,
};

fn lane_look() -> Look {
    Look::new()
        .flex()
        .max_h_full()
        .w_72()
        .flex_shrink_0()
        .flex_col()
        .rounded(theme().radius_xl)
        .transition(Moves::COLORS, 150, Curve::Default)
}

fn card_grab_look() -> Look {
    Look::new()
        .cursor_grab()
        .focus_visible(|look| look.ring(px(3.0), theme().ring.opacity(0.25)))
        .active(|look| look.cursor_grabbing())
}

fn empty_lane_look() -> Look {
    Look::new()
        .hairline_border()
        .text_color(theme().muted_foreground)
        .flex()
        .h_20()
        .items_center()
        .justify_center()
        .rounded(theme().radius_lg)
        .border_dashed()
        .px_3()
        .text_center()
        .text_xs()
        .line_height(rems(1.0))
        .transition(Moves::COLORS, 150, Curve::Default)
}

fn create_row_look() -> Look {
    Look::new()
        .text_color(theme().muted_foreground)
        .flex()
        .h_8()
        .w_full()
        .flex_shrink_0()
        .cursor_pointer()
        .items_center()
        .gap_2()
        .rounded(theme().radius_md)
        .px_2()
        .text_size(px(13.0))
        .transition(Moves::COLORS, 150, Curve::Default)
        .hover(|look| {
            look.bg(theme().foreground.opacity(0.05))
                .text_color(theme().foreground)
        })
        .focus_visible(|look| look.ring(px(3.0), theme().ring.opacity(0.25)))
}

const NEAREST: ScrollToOptions = ScrollToOptions {
    behavior: ScrollBehavior::Instant,
    vertical: ScrollLogicalPosition::Nearest,
    horizontal: ScrollLogicalPosition::Nearest,
};

fn sort_transition_of(should_reduce_motion: bool) -> Option<SortTransition> {
    if should_reduce_motion {
        return None;
    }
    Some(SORT_TRANSITION)
}

fn card_variants_of(should_reduce_motion: bool) -> PresenceMotion {
    if should_reduce_motion {
        return CARD_FADE;
    }
    CARD_PRESENCE
}

fn task_count_label(count: usize) -> String {
    if count == 1 {
        return String::from("1 task");
    }
    format!("{count} tasks")
}

fn glyph_of(icon: Icon, look: Look, stroke_width: f64) -> AnyElement {
    icon.draw()
        .look(look)
        .stroke_width(stroke_width as f32)
        .into_any_element()
}

fn shown_ids_of(task_ids: Vec<String>, tasks: &HashMap<String, BoardCard>) -> Vec<String> {
    let known = task_ids
        .into_iter()
        .filter(|task_id| tasks.contains_key(task_id));
    known.collect()
}

fn card_label_of(task: &BoardCard) -> String {
    let worked = format_duration(task.worked_minutes);
    format!("{} {}, {worked} worked", task.number, task.title)
}

fn tracked_look_of(is_tracked: bool) -> Look {
    if is_tracked {
        return tracked_card_look();
    }
    Look::new()
}

fn dragging_look_of(is_dragging: bool) -> Look {
    if is_dragging {
        return Look::new().opacity(0.4);
    }
    Look::new()
}

fn lane_tint_of(is_target: bool) -> Look {
    if is_target {
        return Look::new().bg(theme().primary.opacity(0.06));
    }
    Look::new().bg(theme().foreground.opacity(0.03))
}

fn empty_border_of(is_target: bool) -> Look {
    if is_target {
        return Look::new().border_color(theme().primary.opacity(0.4));
    }
    Look::new().border_color(theme().foreground.opacity(0.2))
}

fn focus_mounted(event: FocusHandle) {
    spawn(async move {
        control::focus(&event);
    });
}

fn scroll_mounted(event: FocusHandle) {
    spawn(async move {
        let _ = page::reveal_node(&event, NEAREST);
    });
}

fn close_on_escape(event: KeyDownEvent, on_close: EventHandler<()>) {
    if html::key_of(&event) != WebKey::Escape {
        return;
    }
    prevent_default();
    on_close.call(());
}

struct LaneCount {
    key: Key,
    value: usize,
}

component!(LaneCount);

impl LaneCount {
    #[track_caller]
    pub fn new() -> Self {
        Self {
            key: Key::here(),
            value: 0,
        }
    }

    pub fn value(mut self, value: usize) -> Self {
        self.value = value;
        self
    }
}

impl RenderOnce for LaneCount {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self { value, .. } = self;

        let label = task_count_label(value);
        div()
            .look(
                Look::new()
                    .bg(theme().foreground.opacity(0.06))
                    .text_color(theme().muted_foreground)
                    .flex()
                    .h_5()
                    .min_w_5()
                    .items_center()
                    .justify_center()
                    .rounded(theme().radius_sm)
                    .px_1p5()
                    .text_xs()
                    .line_height(rems(1.0))
                    .tabular(),
            )
            .child(
                div()
                    .look(Look::new().flex())
                    .data("aria-hidden", true)
                    .child(MotionNumber::new().value(value as f64)),
            )
            .child(div().look(Look::new().sr_only()).child(format!(" {label}")))
    }
}

struct LaneTile {
    key: Key,
    lane: LaneId,
}

component!(LaneTile);

impl LaneTile {
    #[track_caller]
    pub fn new(lane: LaneId) -> Self {
        Self {
            key: Key::here(),
            lane,
        }
    }
}

impl RenderOnce for LaneTile {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self { lane, .. } = self;

        let meta = lane_meta_of(lane);
        let tile_style = Look::new().var("chip", css_color(meta.color));
        let glyph = glyph_of(meta.icon, Look::new().size_3(), 2.25);
        div()
            .look(cn([
                tile_style,
                Look::new()
                    .using(|look, vars| look.chip_3d(vars.color_or("chip", vars.current())))
                    .flex()
                    .size_5()
                    .flex_shrink_0()
                    .items_center()
                    .justify_center()
                    .rounded(theme().radius_md),
            ]))
            .child(glyph)
    }
}

struct SortableTaskCard {
    key: Key,
    task: BoardCard,
    is_new: bool,
}

component!(SortableTaskCard);

impl SortableTaskCard {
    #[track_caller]
    pub fn new(task: BoardCard) -> Self {
        Self {
            key: Key::here(),
            task,
            is_new: false,
        }
    }

    pub fn is_new(mut self, is_new: bool) -> Self {
        self.is_new = is_new;
        self
    }
}

impl RenderOnce for SortableTaskCard {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self { task, is_new, .. } = self;

        let should_reduce_motion = use_prefers_reduced_motion(window, cx);
        let reduces_motion = should_reduce_motion();
        let sortable = use_sortable(
            window,
            cx,
            task.id.clone(),
            sort_transition_of(reduces_motion),
        );
        let is_shown = use_signal(window, cx, || !is_new);
        use_effect(window, cx, {
            let is_shown = is_shown.clone();
            move || is_shown.set(true)
        });
        let presence = use_presence(window, cx, is_shown(), card_variants_of(reduces_motion));
        let tracked = tracked_look_of(task.is_tracked);
        let dragging = dragging_look_of(sortable.is_dragging());
        let look = cn([card_surface_look(), tracked, card_grab_look(), dragging]);
        let label = card_label_of(&task);
        if presence.is_mounted() {
            div()
                .look(presence.look())
                .child(
                    html::tag()
                        .look(look)
                        .role(Role::Button)
                        .tabindex(0)
                        .aria_disabled(false)
                        .aria_pressed(sortable.aria_pressed())
                        .aria_label(label)
                        .child(TaskCardBody::new(task.clone()))
                        .carried(sortable.handle())
                        .carried(sortable),
                )
                .carried(presence)
                .into_any_element()
        } else {
            Empty.into_any_element()
        }
    }
}

struct LaneComposer {
    key: Key,
    lane_label: &'static str,
    on_create: EventHandler<String>,
    on_close: EventHandler<()>,
}

component!(LaneComposer);

impl LaneComposer {
    #[track_caller]
    pub fn new() -> Self {
        Self {
            key: Key::here(),
            lane_label: "",
            on_create: Callback::new(|_| {}),
            on_close: Callback::new(|_| {}),
        }
    }

    pub fn lane_label(mut self, lane_label: &'static str) -> Self {
        self.lane_label = lane_label;
        self
    }

    pub fn on_create(mut self, on_create: impl Fn(String) + 'static) -> Self {
        self.on_create = Callback::new(on_create);
        self
    }

    pub fn on_close(mut self, on_close: impl Fn(()) + 'static) -> Self {
        self.on_close = Callback::new(on_close);
        self
    }
}

impl RenderOnce for LaneComposer {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            lane_label,
            on_create,
            on_close,
            ..
        } = self;

        let title = use_signal(window, cx, String::new);
        let form_look = cn([
            card_surface_look(),
            Look::new().flex().flex_col().gap_2().p_2(),
        ]);
        let field_label = format!("Title of the new task in {lane_label}");
        let create = {
            let title = title.clone();
            move |_: FormEvent| {
                prevent_default();
                let text = title.cloned();
                let trimmed = text.trim().to_string();
                if trimmed.is_empty() {
                    return;
                }
                on_create.call(trimmed);
                title.set(String::new());
            }
        };
        control::form(
            create,
            html::tag()
                .look(form_look)
                .on_mounted(scroll_mounted)
                .child(
                    Input::new()
                        .value(title())
                        .placeholder("Task title")
                        .aria_label(field_label)
                        .on_value_change(move |next: String| title.set(next))
                        .on_key_down({
                            let on_close = on_close.clone();
                            move |event: KeyDownEvent| close_on_escape(event, on_close.clone())
                        })
                        .on_mounted(focus_mounted),
                )
                .child(
                    div()
                        .look(Look::new().flex().items_center().justify_end().gap_1())
                        .child(
                            Button::new()
                                .r#type("button")
                                .variant(ButtonVariant::Ghost)
                                .size(ButtonSize::Sm)
                                .on_click(move |_| on_close.call(()))
                                .child("Cancel"),
                        )
                        .child(
                            Button::new()
                                .r#type("submit")
                                .size(ButtonSize::Sm)
                                .child("Add task"),
                        ),
                ),
        )
    }
}

pub struct BoardLane {
    key: Key,
    lane: LaneId,
    task_ids: Vec<String>,
    tasks: Memo<HashMap<String, BoardCard>>,
    new_task_ids: Signal<HashSet<String>>,
    is_target: bool,
    is_composer_open: bool,
    empty_line: &'static str,
    menu: Option<AnyElement>,
    on_open_composer: EventHandler<LaneId>,
    on_close_composer: EventHandler<()>,
    on_create_task: EventHandler<(LaneId, String)>,
}

component!(BoardLane);

#[allow(dead_code)]
impl BoardLane {
    #[track_caller]
    pub fn new(
        lane: LaneId,
        task_ids: Vec<String>,
        tasks: Memo<HashMap<String, BoardCard>>,
        new_task_ids: Signal<HashSet<String>>,
    ) -> Self {
        Self {
            key: Key::here(),
            lane,
            task_ids,
            tasks,
            new_task_ids,
            is_target: false,
            is_composer_open: false,
            empty_line: "",
            menu: None,
            on_open_composer: Callback::new(|_| {}),
            on_close_composer: Callback::new(|_| {}),
            on_create_task: Callback::new(|_| {}),
        }
    }

    pub fn is_target(mut self, is_target: bool) -> Self {
        self.is_target = is_target;
        self
    }

    pub fn is_composer_open(mut self, is_composer_open: bool) -> Self {
        self.is_composer_open = is_composer_open;
        self
    }

    pub fn empty_line(mut self, empty_line: &'static str) -> Self {
        self.empty_line = empty_line;
        self
    }

    pub fn menu(mut self, menu: impl IntoElement) -> Self {
        self.menu = Some(menu.into_any_element());
        self
    }

    pub fn on_open_composer(mut self, on_open_composer: impl Fn(LaneId) + 'static) -> Self {
        self.on_open_composer = Callback::new(on_open_composer);
        self
    }

    pub fn on_close_composer(mut self, on_close_composer: impl Fn(()) + 'static) -> Self {
        self.on_close_composer = Callback::new(on_close_composer);
        self
    }

    pub fn on_create_task(mut self, on_create_task: impl Fn((LaneId, String)) + 'static) -> Self {
        self.on_create_task = Callback::new(on_create_task);
        self
    }
}

impl RenderOnce for BoardLane {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            lane,
            task_ids,
            tasks,
            new_task_ids,
            is_target,
            is_composer_open,
            empty_line,
            menu,
            on_open_composer,
            on_close_composer,
            on_create_task,
            ..
        } = self;

        let meta = lane_meta_of(lane);
        let droppable = use_droppable(window, cx, lane.value().to_string());
        let all_tasks = tasks.read();
        let shown_ids = shown_ids_of(task_ids, &all_tasks);
        let is_empty = shown_ids.is_empty();
        let add_label = format!("Add a task to {}", meta.label);
        let section_look = cn([lane_look(), lane_tint_of(is_target)]);
        let empty_look = cn([empty_lane_look(), empty_border_of(is_target)]);
        let new_ids = new_task_ids.read();
        div()
            .look(section_look)
            .role(Role::Region)
            .aria_label(meta.label)
            .child(
                div()
                    .look(
                        Look::new()
                            .flex()
                            .h_11()
                            .flex_shrink_0()
                            .items_center()
                            .gap_2()
                            .pr_1p5()
                            .pl_3(),
                    )
                    .child(LaneTile::new(lane))
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .min_w_0()
                                    .truncate()
                                    .text_size(px(13.0))
                                    .font_weight(FontWeight::SEMIBOLD),
                            )
                            .child(meta.label),
                    )
                    .child(LaneCount::new().value(shown_ids.len()))
                    .child(
                        div()
                            .look(Look::new().ml_auto().flex().items_center())
                            .child(
                                Button::new()
                                    .look(Look::new().text_color(theme().muted_foreground))
                                    .variant(ButtonVariant::Ghost)
                                    .size(ButtonSize::IconSm)
                                    .aria_label(add_label)
                                    .on_click({
                                        let lane = lane.clone();
                                        let on_open_composer = on_open_composer.clone();
                                        move |_| on_open_composer.call(lane)
                                    })
                                    .child(PlusIcon::new()),
                            )
                            .children(menu),
                    ),
            )
            .child(
                div()
                    .look(
                        Look::new()
                            .flex()
                            .min_h_0()
                            .flex_1()
                            .flex_col()
                            .gap_2()
                            .overflow_y_scroll()
                            .px_2()
                            .pt_0p5()
                            .pb_2(),
                    )
                    .child(
                        SortableContext::new()
                            .items(shown_ids.clone())
                            .strategy(SortingStrategy::VerticalList)
                            .child(
                                div()
                                    .look(Look::new().flex().flex_col().gap_2())
                                    .role(Role::List)
                                    .children(shown_ids.iter().map(|task_id| {
                                        SortableTaskCard::new(all_tasks[task_id].clone())
                                            .key(task_id.clone())
                                            .is_new(new_ids.contains(task_id))
                                    })),
                            ),
                    )
                    .when(is_empty, |parent| {
                        parent.child(div().look(empty_look).child(empty_line))
                    })
                    .map(|parent| {
                        if is_composer_open {
                            return parent.child(
                                LaneComposer::new()
                                    .lane_label(meta.label)
                                    .on_create(move |title: String| {
                                        on_create_task.call((lane, title))
                                    })
                                    .on_close(move |event| on_close_composer.call(event)),
                            );
                        }
                        parent.child(
                            html::button()
                                .look(create_row_look())
                                .on_click(move |_| on_open_composer.call(lane))
                                .child(PlusIcon::new().look(Look::new().size_4()))
                                .child("Create task"),
                        )
                    }),
            )
            .child(droppable.probe())
    }
}
