use std::cell::Cell;
use std::collections::HashMap;
use std::rc::Rc;

use gpui::{ClickEvent, FocusHandle, KeyDownEvent, Role};
use ndekoui_gpui::control::prevent_default;
use ndekoui_gpui::effect::{Timer, on_cleanup, start_interval, start_timeout, use_cleanup_effect};
use ndekoui_gpui::html::WebKey;
use ndekoui_gpui::icons::{
    ArrowUpIcon, CodeIcon, FileTextIcon, LanguagesIcon, LightbulbIcon, RotateCcwIcon, UndoIcon,
};
use ndekoui_gpui::motion::{
    BoxSides, DragDirection, DragElastic, DragLimits, DragOptions, PanInfo, Point, Target,
    Transition, use_drag, use_moving_look, use_presence,
};
use ndekoui_gpui::prelude::*;
use ndekoui_gpui::text_field::FormEvent;
use ndekoui_gpui::{control, html};

use crate::components::core::motion_number::MotionNumber;
use crate::components::hooks::use_autoplay::{AutoplayOptions, AutoplayStep, use_autoplay};
use crate::components::hooks::use_kept_height::use_kept_height;
use crate::components::lib::demonstration::{PRESS_LEAD_MS, hold, spoken_unless, use_press};
use crate::components::lib::motion_presets::{fade_presence, spring_of};
use crate::components::lib::recipes::control_recipe;
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::components::ui::kbd::Kbd;
use crate::components::ui::live_region::LiveRegion;

use super::parts::use_autosize::use_autosize;

const STEP_PX: f64 = 6.0;

const VISIBLE_CARDS: isize = 3;

const SCALE_STEP: f64 = 0.04;

const EXIT_PX: f64 = 320.0;

const DISMISS_OFFSET: f64 = 96.0;

const DISMISS_SPEED: f64 = 500.0;

const DRAG_ELASTIC: f64 = 0.8;

const FRONT_LAYER: isize = 100;

fn card_base_look() -> Look {
    Look::new()
        .absolute()
        .left_2()
        .right_2()
        .top_0()
        .origin(0.5, 1.0)
}

fn card_height_look() -> Look {
    Look::new().h(rems(7.0))
}

fn card_surface_look() -> Look {
    Look::new()
        .bg(theme().card)
        .ring(theme().hairline, theme().foreground.opacity(0.12))
        .rounded(theme().radius_xl)
        .shadow_css(&[BoxShadow::new(px(0.0), px(1.0), black().opacity(0.05)).blur_radius(px(2.0))])
        .dark(|look| look.ring_color(theme().foreground.opacity(0.15)))
}

fn card_button_look() -> Look {
    Look::new()
        .flex()
        .size_full()
        .items_start()
        .gap_3()
        .rounded_inherit()
        .p_3p5()
        .text_left()
        .transition(Moves::MOVE | Moves::COLORS, 150, Curve::OutStrong)
        .focus_visible(|look| look.ring(px(3.0), theme().ring.opacity(0.25)))
}

fn icon_tile_look() -> Look {
    Look::new()
        .keycap_3d()
        .text_color(theme().muted_foreground)
        .flex()
        .size_8()
        .flex_shrink_0()
        .items_center()
        .justify_center()
        .rounded(theme().radius_lg)
        .svg_default(|look| look.size_4())
}

fn empty_card_look() -> Look {
    Look::new()
        .hairline_border()
        .border_color(theme().foreground.opacity(0.2))
        .absolute()
        .left_2()
        .right_2()
        .top_0()
        .flex()
        .flex_col()
        .items_center()
        .justify_center()
        .gap_2()
        .rounded(theme().radius_xl)
        .border_dashed()
}

fn composer_look() -> Look {
    Look::new()
        .bg(theme().card)
        .ring(theme().hairline, theme().foreground.opacity(0.12))
        .flex()
        .items_end()
        .gap_1p5()
        .rounded(theme().radius_xl)
        .p_1p5()
        .shadow_css(&[BoxShadow::new(px(0.0), px(1.0), black().opacity(0.04)).blur_radius(px(2.0))])
        .transition(Moves::SHADOW, 150, Curve::Default)
        .focus_within(|look| look.ring(px(3.0), theme().ring.opacity(0.25)))
        .dark(|look| look.ring_color(theme().foreground.opacity(0.15)))
}

fn field_look() -> Look {
    Look::new()
        .max_h_auto()
        .min_h_8()
        .border_0()
        .bg(transparent_black())
        .px_1p5()
        .py_1p5()
        .shadow_none()
        .ring_width(px(0.0))
        .focus_visible(|look| look.ring_width(px(0.0)))
        .dark(|look| look.bg(transparent_black()))
}

const EVERY_IDEA: &str = "That was every idea";

const TILT_DEGREES: f64 = 4.0;

const MAX_FIELD_HEIGHT: f64 = 120.0;

const TYPE_MS: u64 = 24;

const PRESS_LEAD: f64 = PRESS_LEAD_MS as f64;

#[derive(Clone, Copy, PartialEq)]
enum DeckIcon {
    FileText,
    Languages,
    Code,
    Lightbulb,
}

#[derive(Clone, Copy, PartialEq)]
struct DeckPrompt {
    id: &'static str,
    icon: DeckIcon,
    prompt: &'static str,
    hint: &'static str,
}

#[derive(Clone, Copy, PartialEq)]
enum DeckSide {
    Left,
    Right,
}

impl DeckSide {
    fn sign(self) -> f64 {
        match self {
            Self::Left => -1.0,
            Self::Right => 1.0,
        }
    }
}

#[derive(Clone, Copy, PartialEq)]
struct Pose {
    x: f64,
    y: f64,
    scale: f64,
    opacity: f64,
}

#[derive(Clone, Copy, PartialEq)]
enum DemoPress {
    Front,
}

const PROMPTS: &[DeckPrompt] = &[
    DeckPrompt {
        id: "summary",
        icon: DeckIcon::FileText,
        prompt: "Summarize this contract and list what I must do before signing",
        hint: "Reads the file you attached",
    },
    DeckPrompt {
        id: "translate",
        icon: DeckIcon::Languages,
        prompt: "Translate my last message into Lingala and keep the same tone",
        hint: "Keeps names and numbers as they are",
    },
    DeckPrompt {
        id: "bug",
        icon: DeckIcon::Code,
        prompt: "Find why the invoice total is off by a cent and fix it",
        hint: "Looks at the staged changes first",
    },
    DeckPrompt {
        id: "ideas",
        icon: DeckIcon::Lightbulb,
        prompt: "Give me five names for a small neighbourhood delivery service",
        hint: "Short names that are easy to say",
    },
];

#[derive(Clone, PartialEq)]
struct DeckActions {
    next: Callback<()>,
    pick: Callback<()>,
}

#[derive(Clone, Copy, PartialEq)]
struct DeckHandle {
    actions: CopyValue<Option<DeckActions>>,
}

impl DeckHandle {
    fn next(&self) {
        let Some(actions) = self.actions.cloned() else {
            return;
        };
        actions.next.call(());
    }

    fn pick(&self) {
        let Some(actions) = self.actions.cloned() else {
            return;
        };
        actions.pick.call(());
    }
}

#[track_caller]
fn use_deck_handle(window: &mut Window, cx: &mut App) -> DeckHandle {
    let actions = use_hook(window, cx, || CopyValue::new(None));
    DeckHandle { actions }
}

fn icon_of(icon: DeckIcon) -> AnyElement {
    match icon {
        DeckIcon::FileText => FileTextIcon::new().into_any_element(),
        DeckIcon::Languages => LanguagesIcon::new().into_any_element(),
        DeckIcon::Code => CodeIcon::new().into_any_element(),
        DeckIcon::Lightbulb => LightbulbIcon::new().into_any_element(),
    }
}

fn side_of_sign(value: f64) -> DeckSide {
    if value < 0.0 {
        return DeckSide::Left;
    }
    DeckSide::Right
}

fn side_of(offset: f64, speed: f64) -> DeckSide {
    if offset != 0.0 {
        return side_of_sign(offset);
    }
    side_of_sign(speed)
}

fn side_in(sides: &HashMap<&'static str, DeckSide>, id: &str) -> DeckSide {
    let side = sides.get(id).copied();
    side.unwrap_or(DeckSide::Right)
}

fn rank_of(position: usize, index: usize) -> isize {
    let position = position as isize;
    let index = index as isize;
    position - index
}

fn pose_of(rank: isize, side: DeckSide) -> Pose {
    if rank < 0 {
        let x = side.sign() * EXIT_PX;
        return Pose {
            x,
            y: 0.0,
            scale: 1.0,
            opacity: 0.0,
        };
    }
    let deepest = VISIBLE_CARDS - 1;
    let depth = rank.min(deepest);
    let layer = depth as f64;
    let y = layer * STEP_PX;
    let shrink = layer * SCALE_STEP;
    let scale = 1.0 - shrink;
    let is_hidden = rank >= VISIBLE_CARDS;
    if is_hidden {
        return Pose {
            x: 0.0,
            y,
            scale,
            opacity: 0.0,
        };
    }
    Pose {
        x: 0.0,
        y,
        scale,
        opacity: 1.0,
    }
}

fn target_of(pose: Pose) -> Target {
    Target {
        y: Some(pose.y),
        scale: Some(pose.scale),
        opacity: Some(pose.opacity),
        ..Target::NONE
    }
}

/// The card leans to the side it is pulled to.
fn tilt_of(x: f64) -> f32 {
    let reach = x / EXIT_PX;
    let held = reach.clamp(-1.0, 1.0);
    let degrees = held * TILT_DEGREES;
    degrees as f32
}

fn z_index_of(rank: isize) -> i32 {
    let layer = FRONT_LAYER - rank;
    layer as i32
}

/// Before the deck has been drawn once, its cards take their place at once.
fn glide_of(is_live: bool, glide: Transition) -> Transition {
    if is_live {
        return glide;
    }
    Transition::Instant
}

fn drag_of(is_front: bool) -> Option<DragDirection> {
    if is_front {
        return Some(DragDirection::X);
    }
    None
}

fn held_in_place() -> DragLimits {
    let sides = BoxSides {
        left: Some(0.0),
        right: Some(0.0),
        ..BoxSides::default()
    };
    DragLimits::Sides(sides)
}

fn should_leave(info: &PanInfo) -> bool {
    let is_far_enough = info.offset.x.abs() > DISMISS_OFFSET;
    let is_fast_enough = info.velocity.x.abs() > DISMISS_SPEED;
    is_far_enough || is_fast_enough
}

fn front_tone_of(is_front: bool) -> Look {
    if is_front {
        return Look::new()
            .cursor_grab()
            .active(|look| look.cursor_grabbing());
    }
    Look::new().pointer_events_none()
}

fn pressed_tone_of(is_pressed: bool) -> Look {
    if is_pressed {
        return Look::new().scale(0.97).bg(theme().foreground.opacity(0.03));
    }
    Look::new()
}

fn tab_index_of(is_front: bool) -> &'static str {
    if is_front {
        return "0";
    }
    "-1"
}

fn empty_text_of(count: usize) -> &'static str {
    if count == 0 {
        return "No suggestions yet";
    }
    EVERY_IDEA
}

fn dismiss_notice_of(following: Option<&DeckPrompt>) -> String {
    let Some(following) = following else {
        return EVERY_IDEA.to_string();
    };
    format!("Next idea: {}", following.prompt)
}

fn focus(target: Option<FocusHandle>) {
    let Some(target) = target else {
        return;
    };
    spawn(async move {
        control::focus(&target);
    });
}

fn prefix_of(text: &str, length: usize) -> String {
    let typed = text.chars().take(length);
    typed.collect()
}

fn has_text_of(text: &str) -> bool {
    let trimmed = text.trim();
    !trimmed.is_empty()
}

#[allow(dead_code)]
struct DeckCard {
    key: Key,
    prompt: DeckPrompt,
    rank: isize,
    side: DeckSide,
    is_pressed: bool,
    glide: Transition,
    is_live: bool,
    on_dismiss: Callback<DeckSide>,
    on_pick: Callback<()>,
    on_button_mounted: Callback<(&'static str, FocusHandle)>,
    on_focus_change: Callback<bool>,
}

component!(DeckCard);

#[allow(dead_code)]
impl DeckCard {
    #[track_caller]
    pub fn new(prompt: DeckPrompt, side: DeckSide, glide: Transition) -> Self {
        Self {
            key: Key::here(),
            prompt,
            rank: 0,
            side,
            is_pressed: false,
            glide,
            is_live: false,
            on_dismiss: Callback::new(|_| {}),
            on_pick: Callback::new(|_| {}),
            on_button_mounted: Callback::new(|_| {}),
            on_focus_change: Callback::new(|_| {}),
        }
    }

    pub fn rank(mut self, rank: isize) -> Self {
        self.rank = rank;
        self
    }

    pub fn is_pressed(mut self, is_pressed: bool) -> Self {
        self.is_pressed = is_pressed;
        self
    }

    pub fn is_live(mut self, is_live: bool) -> Self {
        self.is_live = is_live;
        self
    }

    pub fn on_dismiss(mut self, on_dismiss: impl Fn(DeckSide) + 'static) -> Self {
        self.on_dismiss = Callback::new(on_dismiss);
        self
    }

    pub fn on_pick(mut self, on_pick: impl Fn(()) + 'static) -> Self {
        self.on_pick = Callback::new(on_pick);
        self
    }

    pub fn on_button_mounted(
        mut self,
        on_button_mounted: impl Fn((&'static str, FocusHandle)) + 'static,
    ) -> Self {
        self.on_button_mounted = Callback::new(on_button_mounted);
        self
    }

    pub fn on_focus_change(mut self, on_focus_change: impl Fn(bool) + 'static) -> Self {
        self.on_focus_change = Callback::new(on_focus_change);
        self
    }
}

impl RenderOnce for DeckCard {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            prompt,
            rank,
            side,
            is_pressed,
            glide,
            is_live,
            on_dismiss,
            on_pick,
            on_button_mounted,
            on_focus_change,
            ..
        } = self;

        let was_dragged = use_hook(window, cx, || CopyValue::new(false));
        let is_front = rank == 0;
        let pose = pose_of(rank, side);
        let start_drag = use_callback(window, cx, {
            let was_dragged = was_dragged.clone();
            move |_: PanInfo| was_dragged.set(true)
        });
        let end_drag = use_callback(window, cx, {
            let was_dragged = was_dragged.clone();
            move |info: PanInfo| {
                let forgotten = was_dragged;
                start_timeout(move || forgotten.set(false), 0);
                if !should_leave(&info) {
                    return;
                }
                let side = side_of(info.offset.x, info.velocity.x);
                on_dismiss.call(side);
            }
        });
        let drag = use_drag(
            window,
            cx,
            DragOptions {
                limits: held_in_place(),
                elastic: DragElastic::Uniform(DRAG_ELASTIC),
                on_start: Some(start_drag),
                on_end: Some(end_drag),
                ..DragOptions::new(drag_of(is_front))
            },
        );
        let placed_x = use_hook(window, cx, || CopyValue::new(pose.x));
        use_reactive_effect(window, cx, (pose.x, glide), {
            let drag = drag.clone();
            move |(target, glide)| {
                let is_placed = *placed_x.peek() == target;
                if is_placed {
                    return;
                }
                placed_x.set(target);
                let point = Point { x: target, y: 0.0 };
                drag.animate_to(point, glide);
            }
        });
        let pick = move |_: ClickEvent| {
            let has_dragged = *was_dragged.peek();
            if has_dragged {
                return;
            }
            on_pick.call(());
        };
        let tone = front_tone_of(is_front);
        let card_look = cn([
            card_base_look(),
            card_height_look(),
            card_surface_look(),
            tone,
        ]);
        let is_shown_pressed = is_pressed && is_front;
        let button_look = cn([card_button_look(), pressed_tone_of(is_shown_pressed)]);
        let tilt = tilt_of(drag.offset().x);
        let timing = glide_of(is_live, glide);
        let placed = use_moving_look(window, cx, &target_of(pose), &timing, 0.0, false);
        let prompt_id = prompt.id;
        html::tag()
            .look(cn([
                card_look,
                placed,
                Look::new().z(z_index_of(rank)).rotate(tilt),
            ]))
            .inert(!is_front)
            .child(
                html::button()
                    .look(button_look)
                    .tabindex((html::number(tab_index_of(is_front))) as i32)
                    .on_click(pick)
                    .on_mounted(move |event: FocusHandle| {
                        on_button_mounted.call((prompt_id, event))
                    })
                    .on_focus({
                        let on_focus_change = on_focus_change.clone();
                        move |_| on_focus_change.call(true)
                    })
                    .on_blur(move |_| on_focus_change.call(false))
                    .child(div().look(icon_tile_look()).child(icon_of(prompt.icon)))
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .flex()
                                    .h_full()
                                    .min_w_0()
                                    .flex_1()
                                    .flex_col()
                                    .gap_1(),
                            )
                            .child(
                                div()
                                    .look(
                                        Look::new()
                                            .line_clamp(3)
                                            .text_sm()
                                            .line_height(rems(1.25))
                                            .font_weight(FontWeight::MEDIUM),
                                    )
                                    .child(prompt.prompt),
                            )
                            .child(
                                div()
                                    .look(
                                        Look::new()
                                            .text_color(theme().muted_foreground)
                                            .mt_auto()
                                            .truncate()
                                            .text_xs()
                                            .line_height(rems(1.0)),
                                    )
                                    .child(prompt.hint),
                            ),
                    ),
            )
            .carried(drag)
    }
}

struct PromptDeck {
    key: Key,
    prompts: &'static [DeckPrompt],
    on_pick: Callback<DeckPrompt>,
    handle: DeckHandle,
    is_front_pressed: bool,
    reset_token: u32,
    is_demonstrating: bool,
}

component!(PromptDeck);

impl PromptDeck {
    #[track_caller]
    pub fn new(prompts: &'static [DeckPrompt], handle: DeckHandle) -> Self {
        Self {
            key: Key::here(),
            prompts,
            on_pick: Callback::new(|_| {}),
            handle,
            is_front_pressed: false,
            reset_token: 0,
            is_demonstrating: false,
        }
    }

    pub fn on_pick(mut self, on_pick: impl Fn(DeckPrompt) + 'static) -> Self {
        self.on_pick = Callback::new(on_pick);
        self
    }

    pub fn is_front_pressed(mut self, is_front_pressed: bool) -> Self {
        self.is_front_pressed = is_front_pressed;
        self
    }

    pub fn reset_token(mut self, reset_token: u32) -> Self {
        self.reset_token = reset_token;
        self
    }

    pub fn is_demonstrating(mut self, is_demonstrating: bool) -> Self {
        self.is_demonstrating = is_demonstrating;
        self
    }
}

impl RenderOnce for PromptDeck {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            prompts,
            on_pick,
            handle,
            is_front_pressed,
            reset_token,
            is_demonstrating,
            ..
        } = self;

        let index = use_signal(window, cx, || 0_usize);
        let sides = use_signal(window, cx, HashMap::<&'static str, DeckSide>::new);
        let notice = use_signal(window, cx, String::new);
        let is_live = use_signal(window, cx, || false);
        let card_buttons = use_hook(window, cx, || {
            CopyValue::new(HashMap::<&'static str, FocusHandle>::new())
        });
        let card_focus = use_hook(window, cx, || CopyValue::new(false));
        let should_focus_front = use_hook(window, cx, || CopyValue::new(false));
        let seen_token = use_hook(window, cx, || CopyValue::new(reset_token));
        let should_reduce_motion = use_prefers_reduced_motion(window, cx);
        let glide = spring_of(should_reduce_motion());
        let current = index();
        let count = prompts.len();
        let is_empty = current >= count;
        let is_at_start = current == 0;
        let next_shown = current + 1;
        let shown = next_shown.min(count);
        let shown_value = shown as f64;
        let empty = use_presence(window, cx, is_empty, fade_presence());
        let empty_text = empty_text_of(count);
        let has_prompts = count > 0;
        use_effect(window, cx, {
            let is_live = is_live.clone();
            move || is_live.set(true)
        });
        use_reactive_effect(window, cx, (reset_token,), {
            let index = index.clone();
            move |(token,)| {
                let is_seen = *seen_token.peek() == token;
                if is_seen {
                    return;
                }
                seen_token.set(token);
                index.set(0);
            }
        });
        use_effect(window, cx, {
            let card_buttons = card_buttons.clone();
            let index = index.clone();
            let should_focus_front = should_focus_front.clone();
            move || {
                let front_index = index();
                let should_focus = *should_focus_front.peek();
                if !should_focus {
                    return;
                }
                let Some(front) = prompts.get(front_index) else {
                    return;
                };
                should_focus_front.set(false);
                let button = card_buttons.peek().get(front.id).cloned();
                focus(button);
            }
        });
        let register = use_callback(
            window,
            cx,
            move |(id, button): (&'static str, FocusHandle)| {
                card_buttons.with_mut(|all| {
                    all.insert(id, button);
                });
            },
        );
        let note_card_focus = use_callback(window, cx, {
            let card_focus = card_focus.clone();
            move |is_focused: bool| card_focus.set(is_focused)
        });
        let take_empty_focus = {
            let should_focus_front = should_focus_front.clone();
            move |event: FocusHandle| {
                let should_focus = *should_focus_front.peek();
                if !should_focus {
                    return;
                }
                should_focus_front.set(false);
                focus(Some(event));
            }
        };
        let dismiss_front = use_callback(window, cx, {
            let card_focus = card_focus.clone();
            let index = index.clone();
            let notice = notice.clone();
            let should_focus_front = should_focus_front.clone();
            let sides = sides.clone();
            move |side: DeckSide| {
                let front_index = *index.peek();
                let Some(front) = prompts.get(front_index) else {
                    return;
                };
                should_focus_front.set(*card_focus.peek());
                sides.with_mut(|all| {
                    all.insert(front.id, side);
                });
                index.set(front_index + 1);
                let following = prompts.get(front_index + 1);
                notice.set(dismiss_notice_of(following));
            }
        });
        let previous = {
            let index = index.clone();
            let notice = notice.clone();
            move || {
                let front_index = *index.peek();
                if front_index == 0 {
                    return;
                }
                let back_index = front_index - 1;
                let Some(back) = prompts.get(back_index) else {
                    return;
                };
                should_focus_front.set(*card_focus.peek());
                index.set(back_index);
                notice.set(format!("Back to: {}", back.prompt));
            }
        };
        let show_again = {
            let index = index.clone();
            let notice = notice.clone();
            move || {
                index.set(0);
                notice.set("The ideas are back".to_string());
            }
        };
        let pick = use_callback(window, cx, {
            let notice = notice.clone();
            move |()| {
                let front_index = *index.peek();
                let Some(front) = prompts.get(front_index).copied() else {
                    return;
                };
                notice.set(format!("Using: {}", front.prompt));
                on_pick.call(front);
            }
        });
        let next = use_callback(window, cx, {
            let dismiss_front = dismiss_front.clone();
            move |()| dismiss_front.call(DeckSide::Right)
        });
        let kept = handle.actions;
        kept.set(Some(DeckActions {
            next,
            pick: pick.clone(),
        }));
        let handle_keys = {
            let dismiss_front = dismiss_front.clone();
            move |event: KeyDownEvent| {
                let modifiers = event.keystroke.modifiers;
                let is_meta = modifiers.platform;
                let is_control = modifiers.control;
                let is_alt = modifiers.alt;
                let is_command = is_meta || is_control;
                let has_modifier = is_command || is_alt;
                if has_modifier {
                    return;
                }
                match html::key_of(&event) {
                    WebKey::ArrowRight => {
                        prevent_default();
                        dismiss_front.call(DeckSide::Right);
                    }
                    WebKey::ArrowLeft => {
                        prevent_default();
                        dismiss_front.call(DeckSide::Left);
                    }
                    _ => {}
                }
            }
        };
        let all_sides = sides();
        let is_live_now = is_live();
        let notice_text = notice();
        let message = spoken_unless(is_demonstrating, &notice_text).to_string();
        let empty_look = cn([empty_card_look(), card_height_look()]);
        html::tag()
            .look(Look::new().container().flex().w_full().flex_col().gap_3())
            .on_key_down(handle_keys)
            .child(
                div()
                    .look(
                        Look::new()
                            .relative()
                            .mx_neg_2()
                            .h(px(124.0))
                            .overflow_x_clip(),
                    )
                    .role(Role::Group)
                    .aria_label("Suggested prompts")
                    .children(prompts.iter().enumerate().map(|(position, prompt)| {
                        DeckCard::new(*prompt, side_in(&all_sides, prompt.id), glide)
                            .key(prompt.id)
                            .rank(rank_of(position, current))
                            .is_pressed(is_front_pressed)
                            .is_live(is_live_now)
                            .on_dismiss({
                                let dismiss_front = dismiss_front.clone();
                                move |event| dismiss_front.call(event)
                            })
                            .on_pick({
                                let pick = pick.clone();
                                move |event| pick.call(event)
                            })
                            .on_button_mounted({
                                let register = register.clone();
                                move |event| register.call(event)
                            })
                            .on_focus_change({
                                let note_card_focus = note_card_focus.clone();
                                move |event| note_card_focus.call(event)
                            })
                    }))
                    .when(empty.is_mounted(), |parent| {
                        parent.child(
                            div()
                                .look(cn([empty_look, empty.look()]))
                                .child(
                                    div()
                                        .look(
                                            Look::new()
                                                .text_color(theme().muted_foreground)
                                                .text_size(px(13.0)),
                                        )
                                        .child(empty_text),
                                )
                                .when(has_prompts, |parent| {
                                    parent.child(
                                        Button::new()
                                            .variant(ButtonVariant::Outline)
                                            .size(ButtonSize::Sm)
                                            .on_click(move |_| show_again())
                                            .on_mounted(take_empty_focus)
                                            .child(RotateCcwIcon::new())
                                            .child("Show them again"),
                                    )
                                })
                                .carried(empty),
                        )
                    }),
            )
            .child(
                div()
                    .look(
                        Look::new()
                            .flex()
                            .h_7()
                            .items_center()
                            .justify_between()
                            .gap_3()
                            .px_1(),
                    )
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .text_color(theme().muted_foreground)
                                    .flex()
                                    .items_baseline()
                                    .gap_1()
                                    .text_xs()
                                    .line_height(rems(1.0)),
                            )
                            .child(MotionNumber::new().value(shown_value))
                            .child(format!(" of {count}")),
                    )
                    .child(
                        Button::new()
                            .look(Look::new().text_color(theme().muted_foreground))
                            .variant(ButtonVariant::Ghost)
                            .size(ButtonSize::Sm)
                            .disabled(is_at_start)
                            .focusable_when_disabled(true)
                            .on_click(move |_| previous())
                            .child(UndoIcon::new())
                            .child("Back"),
                    ),
            )
            .child(
                div()
                    .look(
                        Look::new()
                            .text_color(theme().muted_foreground)
                            .hidden()
                            .items_center()
                            .gap_1()
                            .px_1()
                            .text_xs()
                            .line_height(rems(1.0))
                            .at_container(px(384.0), |look| look.flex()),
                    )
                    .child(Kbd::new().child("←"))
                    .child(Kbd::new().child("→"))
                    .child(" send a card away, ")
                    .child(Kbd::new().child("Enter"))
                    .child(" uses it"),
            )
            .child(LiveRegion::new().message(message))
    }
}

struct TypedComposer {
    key: Key,
    value: String,
    on_value_change: Callback<String>,
    on_send: Callback<()>,
}

component!(TypedComposer);

impl TypedComposer {
    #[track_caller]
    pub fn new() -> Self {
        Self {
            key: Key::here(),
            value: String::new(),
            on_value_change: Callback::new(|_| {}),
            on_send: Callback::new(|_| {}),
        }
    }

    pub fn value(mut self, value: impl Into<String>) -> Self {
        self.value = value.into();
        self
    }

    pub fn on_value_change(mut self, on_value_change: impl Fn(String) + 'static) -> Self {
        self.on_value_change = Callback::new(on_value_change);
        self
    }

    pub fn on_send(mut self, on_send: impl Fn(()) + 'static) -> Self {
        self.on_send = Callback::new(on_send);
        self
    }
}

impl RenderOnce for TypedComposer {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            value,
            on_value_change,
            on_send,
            ..
        } = self;

        let has_text = has_text_of(&value);
        let autosize = use_autosize(window, cx, &value, MAX_FIELD_HEIGHT);
        div()
            .look(composer_look())
            .child(
                html::textarea()
                    .look(cn([control_recipe(), field_look()]))
                    .value(value)
                    .on_input(move |event: FormEvent| on_value_change.call(event.value()))
                    .rows(1)
                    .aria_label("Message")
                    .placeholder("Pick an idea or write your own")
                    .data(autosize.data_name(), true)
                    .grows_to(autosize.grows_to()),
            )
            .child(
                Button::new()
                    .size(ButtonSize::Icon)
                    .aria_label("Send")
                    .disabled(!has_text)
                    .focusable_when_disabled(true)
                    .on_click(move |_| on_send.call(()))
                    .child(ArrowUpIcon::new()),
            )
    }
}

pub struct Prompt11 {
    key: Key,
}

component!(Prompt11);
ndekoui_gpui::default_new!(Prompt11);

#[allow(dead_code)]
impl Prompt11 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for Prompt11 {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let round = use_signal(window, cx, || 0_u32);
        let draft = use_signal(window, cx, String::new);
        let job = use_signal(window, cx, || None::<String>);
        let deck = use_deck_handle(window, cx);
        let (pressed, press) = use_press::<DemoPress>(window, cx);
        use_cleanup_effect(window, cx, {
            let draft = draft.clone();
            let job = job.clone();
            move || {
                let Some(text) = job() else {
                    return;
                };
                let total = text.chars().count();
                let mut length = 0_usize;
                let running = Rc::new(Cell::new(None::<Timer>));
                let own_timer = running.clone();
                let type_next = {
                    let draft = draft.clone();
                    move || {
                        length += 1;
                        let typed = prefix_of(&text, length);
                        draft.set(typed);
                        let is_done = length >= total;
                        if !is_done {
                            return;
                        }
                        let Some(timer) = own_timer.get() else {
                            return;
                        };
                        timer.clear();
                    }
                };
                let interval = start_interval(type_next, TYPE_MS);
                running.set(Some(interval));
                on_cleanup(move || interval.clear());
            }
        });
        let take_idea = use_callback(window, cx, {
            let job = job.clone();
            move |prompt: DeckPrompt| {
                let text = prompt.prompt.to_string();
                job.set(Some(text));
            }
        });
        let edit_draft = use_callback(window, cx, {
            let draft = draft.clone();
            let job = job.clone();
            move |text: String| {
                job.set(None);
                draft.set(text);
            }
        });
        let send_draft = use_callback(window, cx, {
            let draft = draft.clone();
            let job = job.clone();
            move |()| {
                job.set(None);
                draft.set(String::new());
            }
        });
        let steps = vec![
            AutoplayStep::new(1800.0, {
                let deck = deck.clone();
                move || deck.next()
            }),
            AutoplayStep::new(1600.0, {
                let deck = deck.clone();
                move || deck.next()
            }),
            AutoplayStep::new(1500.0, move || press.call(DemoPress::Front)),
            AutoplayStep::new(PRESS_LEAD, {
                let deck = deck.clone();
                move || deck.pick()
            }),
            AutoplayStep::new(3600.0, hold),
        ];
        let options = AutoplayOptions::new().loop_after(1600.0).on_reset({
            let draft = draft.clone();
            let round = round.clone();
            move || {
                job.set(None);
                draft.set(String::new());
                round.with_mut(|current| *current += 1);
            }
        });
        let autoplay = use_autoplay(window, cx, steps, options);
        let kept = use_kept_height(window, cx);
        let is_front_pressed = pressed() == Some(DemoPress::Front);
        let is_demonstrating = autoplay.is_autoplaying();
        let reset_token = round();
        let typed = draft();

        div()
            .look(cn([
                Look::new()
                    .flex()
                    .min_h(rems(17.0))
                    .w_full()
                    .max_w(rems(28.0))
                    .flex_col()
                    .gap_3(),
                Look::new().min_h(kept.min_height()),
            ]))
            .child(
                PromptDeck::new(PROMPTS, deck)
                    .on_pick(move |event| take_idea.call(event))
                    .is_front_pressed(is_front_pressed)
                    .reset_token(reset_token)
                    .is_demonstrating(is_demonstrating),
            )
            .child(
                TypedComposer::new()
                    .value(typed)
                    .on_value_change(move |event| edit_draft.call(event))
                    .on_send(move |event| send_draft.call(event)),
            )
            .child(autoplay.probe())
            .child(kept.probe())
    }
}
