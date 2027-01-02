use gpui::Role;
use ndekoui_gpui::html;
use ndekoui_gpui::html::PointerEvent;
use ndekoui_gpui::icons::{ChevronsUpDownIcon, PlusIcon, XIcon};
use ndekoui_gpui::motion::{
    CubicBezier, PresenceMode, PresenceMotion, PresenceRow, Target, Transition, use_presence,
    use_presence_list, use_row_presence,
};
use ndekoui_gpui::prelude::*;

use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::components::ui::status_orb::{StatusOrb, StatusOrbSize, StatusOrbTone};

#[derive(Clone, Copy, PartialEq)]
struct ToastMessage {
    tone: StatusOrbTone,
    title: &'static str,
    description: &'static str,
}

#[derive(Clone, Copy, PartialEq)]
struct StackToast {
    id: u32,
    message: ToastMessage,
}

const MESSAGES: [ToastMessage; 4] = [
    ToastMessage {
        tone: StatusOrbTone::Success,
        title: "Invite sent to priya@example.com",
        description: "She joins Atlas Redesign as a member",
    },
    ToastMessage {
        tone: StatusOrbTone::Info,
        title: "Weekly digest is ready",
        description: "12 tasks closed across 3 teams",
    },
    ToastMessage {
        tone: StatusOrbTone::Warning,
        title: "Last week is still open",
        description: "Submit the timesheet before Friday",
    },
    ToastMessage {
        tone: StatusOrbTone::Error,
        title: "The export did not finish",
        description: "The file went past the 50 MB limit",
    },
];

const INITIAL_TOASTS: [StackToast; 3] = [
    StackToast {
        id: 3,
        message: MESSAGES[2],
    },
    StackToast {
        id: 2,
        message: MESSAGES[1],
    },
    StackToast {
        id: 1,
        message: MESSAGES[0],
    },
];

const TOAST_HEIGHT: f64 = 64.0;
const TOAST_GAP: f64 = 8.0;
const PEEK: f64 = 10.0;
const STACKED_LAYERS: usize = 3;
const MAX_TOASTS: usize = 4;
const LAYER_SCALE_STEP: f64 = 0.05;

const EASE_OUT_STRONG: CubicBezier = CubicBezier::new(0.23, 1.0, 0.32, 1.0);

const SPRING: Transition = Transition::spring(0.35, 0.0);
const INSTANT: Transition = Transition::Instant;
const LEAVE: Transition = Transition::tween(0.12, EASE_OUT_STRONG);

const OPACITY_DEFAULT: Transition = Transition::tween(0.3, CubicBezier::new(0.25, 0.1, 0.35, 1.0));

const EMPTY_MOTION: PresenceMotion = PresenceMotion {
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
    transition: OPACITY_DEFAULT,
    delay: 0.0,
    exit_transition: LEAVE,
    exit_delay: 0.0,
};

fn toast_look() -> Look {
    Look::new()
        .surface_raised()
        .absolute()
        .left_0()
        .right_0()
        .top_0()
        .flex()
        .h_16()
        .origin(0.5, 1.0)
        .items_center()
        .gap_3()
        .rounded(theme().radius_xl)
        .pl_3p5()
        .pr_2()
}

fn empty_look() -> Look {
    Look::new()
        .hairline_border()
        .border_color(theme().border)
        .text_color(theme().muted_foreground)
        .absolute()
        .inset_0()
        .flex()
        .items_center()
        .justify_center()
        .rounded(theme().radius_xl)
        .border_dashed()
        .text_size(px(13.0))
}

#[derive(Clone, Copy, PartialEq)]
struct Placement {
    y: f64,
    scale: f64,
    opacity: f64,
}

#[derive(Clone, Copy, PartialEq)]
struct Layer {
    placement: Placement,
    z_index: usize,
}

const TOP_LAYER: Layer = Layer {
    placement: Placement {
        y: 0.0,
        scale: 1.0,
        opacity: 1.0,
    },
    z_index: 1,
};

fn placement_of(index: usize, is_expanded: bool) -> Placement {
    if is_expanded {
        let step = TOAST_HEIGHT + TOAST_GAP;
        let position = index as f64;
        let y = position * step;
        return Placement {
            y,
            scale: 1.0,
            opacity: 1.0,
        };
    }
    let deepest_layer = STACKED_LAYERS - 1;
    let deepest = index.min(deepest_layer);
    let layer = deepest as f64;
    let y = layer * PEEK;
    let shrink = layer * LAYER_SCALE_STEP;
    let scale = 1.0 - shrink;
    let is_buried = index >= STACKED_LAYERS;
    if is_buried {
        return Placement {
            y,
            scale,
            opacity: 0.0,
        };
    }
    Placement {
        y,
        scale,
        opacity: 1.0,
    }
}

fn stack_height_of(count: usize, is_expanded: bool) -> f64 {
    if count == 0 {
        return TOAST_HEIGHT;
    }
    if is_expanded {
        let gaps_between = count - 1;
        let gap_count = gaps_between as f64;
        let gaps = gap_count * TOAST_GAP;
        let toast_count = count as f64;
        let toasts_height = toast_count * TOAST_HEIGHT;
        return toasts_height + gaps;
    }
    let layers = count.min(STACKED_LAYERS);
    let peeks_shown = layers - 1;
    let peek_count = peeks_shown as f64;
    let peeks = peek_count * PEEK;
    TOAST_HEIGHT + peeks
}

fn motion_of(should_reduce_motion: bool) -> Transition {
    if should_reduce_motion {
        return INSTANT;
    }
    SPRING
}

fn arrival_offset_of(should_reduce_motion: bool) -> f64 {
    if should_reduce_motion {
        return 0.0;
    }
    -16.0
}

fn with_newest(toasts: &[StackToast], toast: StackToast) -> Vec<StackToast> {
    let mut next = vec![toast];
    next.extend_from_slice(toasts);
    next.truncate(MAX_TOASTS);
    next
}

fn key_of(toast: &StackToast) -> u32 {
    toast.id
}

fn layer_in(toasts: &[StackToast], toast_id: u32, is_expanded: bool) -> Option<Layer> {
    let index = toasts.iter().position(|toast| toast.id == toast_id)?;
    let placement = placement_of(index, is_expanded);
    let z_index = toasts.len() - index;
    Some(Layer { placement, z_index })
}

fn kept_layer(current: Option<Layer>, previous: Option<&Layer>) -> Layer {
    if let Some(layer) = current {
        return layer;
    }
    let last = previous.copied();
    last.unwrap_or(TOP_LAYER)
}

fn row_motion_of(
    placement: Placement,
    arrival_offset: f64,
    transition: Transition,
) -> PresenceMotion {
    PresenceMotion {
        initial: Target {
            y: Some(arrival_offset),
            scale: Some(1.0),
            opacity: Some(0.0),
            ..Target::NONE
        },
        animate: Target {
            y: Some(placement.y),
            scale: Some(placement.scale),
            opacity: Some(placement.opacity),
            ..Target::NONE
        },
        exit: Target {
            y: Some(placement.y),
            scale: Some(placement.scale),
            opacity: Some(0.0),
            ..Target::NONE
        },
        transition,
        delay: 0.0,
        exit_transition: LEAVE,
        exit_delay: 0.0,
    }
}

fn layer_style_of(z_index: usize, is_live: bool, transition: Transition) -> Look {
    let layer = Look::new().z(z_index as i32);
    if !is_live {
        return layer;
    }
    let duration = transition.milliseconds() as u64;
    layer.transition(Moves::MOVE | Moves::OPACITY, duration, Curve::OutStrong)
}

fn stack_style_of(height: f64, is_live: bool, transition: Transition) -> Look {
    let look = Look::new().h(px(height as f32));
    if !is_live {
        return look;
    }
    let duration = transition.milliseconds() as u64;
    look.transition(Moves::SIZE, duration, Curve::OutStrong)
}

#[derive(Clone, Copy, PartialEq)]
struct Stack {
    transition: Transition,
    arrival_offset: f64,
    is_live: bool,
}

struct ToastRow {
    key: Key,
    toast: StackToast,
    presence: PresenceRow,
    current_layer: Option<Layer>,
    stack: Stack,
    on_dismiss: EventHandler<u32>,
}

component!(ToastRow);

impl ToastRow {
    #[track_caller]
    pub fn new(toast: StackToast, presence: PresenceRow, stack: Stack) -> Self {
        Self {
            key: Key::here(),
            toast,
            presence,
            current_layer: None,
            stack,
            on_dismiss: Callback::new(|_| {}),
        }
    }

    pub fn current_layer(mut self, current_layer: Layer) -> Self {
        self.current_layer = Some(current_layer);
        self
    }

    pub fn on_dismiss(mut self, on_dismiss: impl Fn(u32) + 'static) -> Self {
        self.on_dismiss = Callback::new(on_dismiss);
        self
    }
}

impl RenderOnce for ToastRow {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            toast,
            presence,
            current_layer,
            stack,
            on_dismiss,
            ..
        } = self;

        let toast_id = toast.id;
        let message = toast.message;
        let last_layer = use_hook(window, cx, || CopyValue::new(TOP_LAYER));
        let previous = *last_layer.peek();
        let layer = kept_layer(current_layer, Some(&previous));
        last_layer.set(layer);
        let motion = row_motion_of(layer.placement, stack.arrival_offset, stack.transition);
        let presence = use_row_presence(window, cx, presence, motion);
        let lead = layer_style_of(layer.z_index, stack.is_live, stack.transition);
        let look = presence.look();
        let style = cn([lead, look]);
        let dismiss_label = format!("Dismiss {}", message.title);
        div()
            .look(cn([toast_look(), style]))
            .child(StatusOrb::new().tone(message.tone).size(StatusOrbSize::Sm))
            .child(
                div()
                    .look(Look::new().min_w_0().flex_1())
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .truncate()
                                    .text_size(px(13.0))
                                    .line_height(rems(1.25))
                                    .font_weight(FontWeight::MEDIUM),
                            )
                            .child(message.title),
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
                            .child(message.description),
                    ),
            )
            .child(
                Button::new()
                    .look(Look::new().text_color(theme().muted_foreground))
                    .variant(ButtonVariant::Ghost)
                    .size(ButtonSize::IconSm)
                    .aria_label(dismiss_label)
                    .on_click(move |_| on_dismiss.call(toast_id))
                    .child(XIcon::new()),
            )
            .carried(presence)
    }
}

pub struct Notification28 {
    key: Key,
}

component!(Notification28);
ndekoui_gpui::default_new!(Notification28);

#[allow(dead_code)]
impl Notification28 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for Notification28 {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let should_reduce_motion = use_prefers_reduced_motion(window, cx);
        let toasts = use_signal(window, cx, || INITIAL_TOASTS.to_vec());
        let next_id = use_signal(window, cx, || 4_u32);
        let is_hovered = use_signal(window, cx, || false);
        let is_focus_within = use_signal(window, cx, || false);
        let is_pinned_open = use_signal(window, cx, || false);
        let is_live = use_signal(window, cx, || false);
        use_effect(window, cx, {
            let is_live = is_live.clone();
            move || is_live.set(true)
        });
        let is_held = is_hovered() || is_focus_within();
        let is_expanded = is_held || is_pinned_open();
        let count = toasts.read().len();
        let has_toasts = count > 0;
        let transition = motion_of(should_reduce_motion());
        let arrival_offset = arrival_offset_of(should_reduce_motion());
        let stack = Stack {
            transition,
            arrival_offset,
            is_live: is_live(),
        };
        let stack_height = stack_height_of(count, is_expanded);
        let stack_style = stack_style_of(stack_height, is_live(), transition);
        let list = use_presence_list(window, cx, &toasts.read(), key_of, PresenceMode::Sync);
        let rows = list.rows();
        let empty = use_presence(window, cx, !has_toasts, EMPTY_MOTION);
        let send_toast = {
            let toasts = toasts.clone();
            move |_| {
                let id = *next_id.peek();
                let sent_before = id - 1;
                let position = sent_before as usize;
                let message_index = position % MESSAGES.len();
                let message = MESSAGES[message_index];
                let toast = StackToast { id, message };
                let next = with_newest(&toasts.peek(), toast);
                toasts.set(next);
                next_id.set(id + 1);
            }
        };
        let dismiss = {
            let toasts = toasts.clone();
            move |toast_id: u32| toasts.write().retain(|toast| toast.id != toast_id)
        };
        let hover_starts = {
            let is_hovered = is_hovered.clone();
            move |event: PointerEvent| {
                if event.pointer_type() == "mouse" {
                    is_hovered.set(true);
                }
            }
        };
        div()
            .look(
                Look::new()
                    .flex()
                    .w_full()
                    .max_w(rems(22.0))
                    .flex_col()
                    .gap_4(),
            )
            .child(
                html::tag()
                    .look(cn([stack_style, Look::new().relative()]))
                    .role(Role::List)
                    .aria_label("Notifications")
                    .on_pointer_enter(hover_starts)
                    .on_pointer_leave(move |_| is_hovered.set(false))
                    .on_focus_in({
                        let is_focus_within = is_focus_within.clone();
                        move |_| is_focus_within.set(true)
                    })
                    .on_focus_out(move |_| is_focus_within.set(false))
                    .children(rows.into_iter().map(|row| {
                        ToastRow::new(row.item, row.presence, stack)
                            .key(row.key.to_string())
                            .when_some(
                                layer_in(&toasts.read(), row.key, is_expanded),
                                |parent, current_layer| parent.current_layer(current_layer),
                            )
                            .on_dismiss(dismiss)
                    }))
                    .when(empty.is_mounted(), |parent| {
                        parent.child(
                            div()
                                .look(cn([empty_look(), empty.look()]))
                                .child("No notifications, send one to fill the stack")
                                .carried(empty),
                        )
                    }),
            )
            .child(
                div()
                    .look(Look::new().flex().items_center().gap_2())
                    .child(
                        Button::new()
                            .size(ButtonSize::Sm)
                            .variant(ButtonVariant::Outline)
                            .on_click(send_toast)
                            .child(PlusIcon::new())
                            .child("Send a notification"),
                    )
                    .child(
                        Button::new()
                            .look(Look::new().text_color(theme().muted_foreground))
                            .size(ButtonSize::Sm)
                            .variant(ButtonVariant::Ghost)
                            .aria_pressed(is_pinned_open())
                            .disabled(!has_toasts)
                            .on_click(move |_| is_pinned_open.toggle())
                            .child(ChevronsUpDownIcon::new())
                            .child("Keep expanded"),
                    ),
            )
    }
}
