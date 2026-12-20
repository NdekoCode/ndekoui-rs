use std::cell::Cell;
use std::collections::HashMap;
use std::rc::Rc;

use dioxus::prelude::*;
use ndekoui_dioxus::effect::{
    Timer, on_cleanup, start_interval, start_timeout, use_cleanup_effect,
};
use ndekoui_dioxus::icons::{
    ArrowUpIcon, CodeIcon, FileTextIcon, LanguagesIcon, LightbulbIcon, RotateCcwIcon, UndoIcon,
};
use ndekoui_dioxus::motion::{
    BoxSides, DragDirection, DragElastic, DragLimits, DragOptions, PanInfo, Point, Transition,
    use_drag, use_presence,
};
use ndekoui_dioxus::{cn, use_prefers_reduced_motion};

use self::parts::use_autosize::use_autosize;
use crate::components::motion_number::MotionNumber;
use crate::components::use_autoplay::{AutoplayOptions, AutoplayStep, use_autoplay};
use crate::components::use_kept_height::use_kept_height;
use crate::components::demonstration::{PRESS_LEAD_MS, hold, spoken_unless, use_press};
use crate::components::motion_presets::{fade_presence, spring_of};
use crate::components::button::{Button, ButtonSize, ButtonVariant};
use crate::components::kbd::Kbd;
use crate::components::live_region::LiveRegion;
use crate::components::textarea::Textarea;

const STEP_PX: f64 = 6.0;

const VISIBLE_CARDS: isize = 3;

const SCALE_STEP: f64 = 0.04;

const EXIT_PX: f64 = 320.0;

const TILT_DEGREES: f64 = 4.0;

const DISMISS_OFFSET: f64 = 96.0;

const DISMISS_SPEED: f64 = 500.0;

const DRAG_ELASTIC: f64 = 0.8;

/// The front card sits on this layer, each card behind it one lower.
const FRONT_LAYER: isize = 100;

const CARD_BASE: &str = "absolute inset-x-2 top-0 origin-bottom";

const CARD_HEIGHT: &str = "h-28";

const CARD_SURFACE: &str = "bg-card hairline-ring ring-foreground/12 dark:ring-foreground/15 rounded-xl shadow-[0_1px_2px_rgb(0_0_0/0.05)]";

const CARD_BUTTON: &str = "focus-visible:ring-ring/25 flex size-full cursor-[inherit] items-start gap-3 rounded-[inherit] p-3.5 text-start transition-[scale,background-color] duration-150 ease-(--ease-out-strong) outline-none focus-visible:ring-[3px]";

const ICON_TILE: &str = "keycap-3d text-muted-foreground flex size-8 shrink-0 items-center justify-center rounded-lg [&_svg:not([class*=\"size-\"])]:size-4";

const EMPTY_CARD: &str = "hairline-border border-foreground/20 absolute inset-x-2 top-0 flex flex-col items-center justify-center gap-2 rounded-xl border-dashed";

const COMPOSER: &str = "bg-card hairline-ring ring-foreground/12 dark:ring-foreground/15 has-[textarea:focus]:ring-ring/25 flex items-end gap-1.5 rounded-xl p-1.5 shadow-[0_1px_2px_rgb(0_0_0/0.04)] transition-shadow duration-150 has-[textarea:focus]:ring-[3px]";

const FIELD: &str = "max-h-none min-h-8 border-0 bg-transparent px-1.5 py-1.5 shadow-none ring-0 focus-visible:ring-0 dark:bg-transparent";

const EVERY_IDEA: &str = "That was every idea";

/// The namespace Dioxus sets an attribute through `element.style` with.
const STYLE: &str = "style";

const NONE: &str = "none";

const PAN_Y: &str = "pan-y";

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

/// The side a card leaves to.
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

#[derive(Clone, Copy, PartialEq)]
struct DeckActions {
    next: Callback<()>,
    pick: Callback<()>,
}

/// Sends the front card away and uses it from outside, for a
/// demonstration.
#[derive(Clone, Copy, PartialEq)]
struct DeckHandle {
    actions: CopyValue<Option<DeckActions>>,
}

impl DeckHandle {
    /// Sends the front card away to the right, as Right does.
    fn next(&self) {
        let Some(actions) = self.actions.cloned() else {
            return;
        };
        actions.next.call(());
    }

    /// Uses the front card, as pressing it does.
    fn pick(&self) {
        let Some(actions) = self.actions.cloned() else {
            return;
        };
        actions.pick.call(());
    }
}

fn use_deck_handle() -> DeckHandle {
    let actions = use_hook(|| CopyValue::new(None));
    DeckHandle { actions }
}

fn icon_of(icon: DeckIcon) -> Element {
    match icon {
        DeckIcon::FileText => rsx! {
            FileTextIcon {}
        },
        DeckIcon::Languages => rsx! {
            LanguagesIcon {}
        },
        DeckIcon::Code => rsx! {
            CodeIcon {}
        },
        DeckIcon::Lightbulb => rsx! {
            LightbulbIcon {}
        },
    }
}

fn side_of_sign(value: f64) -> DeckSide {
    if value < 0.0 {
        return DeckSide::Left;
    }
    DeckSide::Right
}

/// The side a thrown card leaves to: where it was pulled, or where it was
/// flung when it was let go where it started.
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

/// The card's `transform` as motion writes it: the moves that are not at
/// rest, or `none`. Its `x` is the drag's `translate`.
fn transform_of(pose: Pose) -> String {
    let mut moves = Vec::new();
    if pose.y != 0.0 {
        moves.push(format!("translateY({}px)", pose.y));
    }
    if pose.scale != 1.0 {
        moves.push(format!("scale({})", pose.scale));
    }
    if moves.is_empty() {
        return NONE.to_string();
    }
    moves.join(" ")
}

fn opacity_of(pose: Pose) -> String {
    pose.opacity.to_string()
}

fn z_index_of(rank: isize) -> String {
    let layer = FRONT_LAYER - rank;
    layer.to_string()
}

/// The tilt that follows the card's pull, as `useTransform` maps x from
/// -320, 0 and 320 to -4, 0 and 4 degrees, held at the ends. None while
/// the card is upright.
fn rotate_of(x: f64) -> Option<String> {
    let reach = x / EXIT_PX;
    let held = reach.clamp(-1.0, 1.0);
    let degrees = held * TILT_DEGREES;
    if degrees == 0.0 {
        return None;
    }
    let rotate = format!("{degrees}deg");
    Some(rotate)
}

/// A card moves to its new place with the deck's spring once the page is
/// live, as motion animates a changed `animate`.
fn pose_transition_of(is_live: bool, glide: Transition) -> Option<String> {
    if !is_live {
        return None;
    }
    let timing = glide.css_timing();
    let transform = timing.transition("transform");
    let opacity = timing.transition("opacity");
    let transition = format!("{transform}, {opacity}");
    Some(transition)
}

/// One inline style, set through `element.style` so it leaves the drag's
/// `translate` alone.
fn style_attribute(name: &'static str, value: String) -> Attribute {
    Attribute::new(name, value, Some(STYLE), false)
}

/// What motion renders on the card a press drags, the front one, in its
/// order; the drag's script writes the same once the page is live. Whole
/// or empty, so a change never drops one of them.
fn drag_styles_of(is_front: bool) -> Vec<Attribute> {
    if !is_front {
        return Vec::new();
    }
    vec![
        style_attribute("-webkit-touch-callout", NONE.to_string()),
        style_attribute("-webkit-user-select", NONE.to_string()),
        style_attribute("user-select", NONE.to_string()),
        style_attribute("touch-action", PAN_Y.to_string()),
    ]
}

fn tilt_of(x: f64) -> Vec<Attribute> {
    let Some(rotate) = rotate_of(x) else {
        return Vec::new();
    };
    vec![style_attribute("rotate", rotate)]
}

fn settle_of(is_live: bool, glide: Transition) -> Vec<Attribute> {
    let Some(transition) = pose_transition_of(is_live, glide) else {
        return Vec::new();
    };
    vec![style_attribute("transition", transition)]
}

fn draggable_of(is_front: bool) -> Option<&'static str> {
    is_front.then_some("false")
}

fn drag_of(is_front: bool) -> Option<DragDirection> {
    if is_front {
        return Some(DragDirection::X);
    }
    None
}

/// The card springs back to where it rests unless it leaves.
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

fn front_tone_of(is_front: bool) -> &'static str {
    if is_front {
        return "cursor-grab active:cursor-grabbing";
    }
    "pointer-events-none"
}

fn pressed_tone_of(is_pressed: bool) -> &'static str {
    if is_pressed {
        return "scale-[0.97] bg-foreground/[0.03]";
    }
    ""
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

/// Gives the focus to `target` once the page has drawn it.
fn focus(target: Option<Rc<MountedData>>) {
    let Some(target) = target else {
        return;
    };
    spawn(async move {
        let _ = target.set_focus(true).await;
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

/// One card of the deck: the front one drags sideways and leaves when it
/// is thrown, the ones behind it wait smaller and lower.
#[component]
fn DeckCard(
    prompt: DeckPrompt,
    rank: isize,
    side: DeckSide,
    is_pressed: bool,
    glide: Transition,
    is_live: bool,
    on_dismiss: Callback<DeckSide>,
    on_pick: Callback<()>,
    on_button_mounted: Callback<(&'static str, Rc<MountedData>)>,
    on_focus_change: Callback<bool>,
) -> Element {
    let mut was_dragged = use_hook(|| CopyValue::new(false));
    let is_front = rank == 0;
    let pose = pose_of(rank, side);
    let start_drag = use_callback(move |_: PanInfo| was_dragged.set(true));
    let end_drag = use_callback(move |info: PanInfo| {
        let mut forgotten = was_dragged;
        start_timeout(move || forgotten.set(false), 0);
        if !should_leave(&info) {
            return;
        }
        let side = side_of(info.offset.x, info.velocity.x);
        on_dismiss.call(side);
    });
    let drag = use_drag(DragOptions {
        limits: held_in_place(),
        elastic: DragElastic::Uniform(DRAG_ELASTIC),
        on_start: Some(start_drag),
        on_end: Some(end_drag),
        ..DragOptions::new(drag_of(is_front))
    });
    // The card leaves or comes back along x with the deck's spring, from
    // where the drag let it go and with its speed, as `animate` moves the
    // `x` the drag moves.
    let mut placed_x = use_hook(|| CopyValue::new(pose.x));
    let follow_x = use_reactive((&pose.x, &glide), move |(target, glide)| {
        let is_placed = *placed_x.peek() == target;
        if is_placed {
            return;
        }
        placed_x.set(target);
        let point = Point { x: target, y: 0.0 };
        drag.animate_to(point, glide);
    });
    use_effect(follow_x);
    let pick = move |_: MouseEvent| {
        let has_dragged = *was_dragged.peek();
        if has_dragged {
            return;
        }
        on_pick.call(());
    };
    let tone = front_tone_of(is_front);
    let card_class = cn(&[CARD_BASE, CARD_HEIGHT, CARD_SURFACE, tone]);
    let is_shown_pressed = is_pressed && is_front;
    let button_class = cn(&[CARD_BUTTON, pressed_tone_of(is_shown_pressed)]);
    let offset = drag.offset();
    let drag_styles = drag_styles_of(is_front);
    let tilt = tilt_of(offset.x);
    let settle = settle_of(is_live, glide);
    let prompt_id = prompt.id;
    rsx! {
        div {
            inert: !is_front,
            draggable: draggable_of(is_front),
            z_index: z_index_of(rank),
            opacity: opacity_of(pose),
            transform: transform_of(pose),
            class: card_class,
            "data-ndekoui-drag": drag.mark(),
            onmounted: move |event| drag.on_mounted(event),
            ..drag_styles,
            ..tilt,
            ..settle,
            button {
                r#type: "button",
                "data-deck-card": "",
                tabindex: tab_index_of(is_front),
                onclick: pick,
                onmounted: move |event: MountedEvent| on_button_mounted.call((prompt_id, event.data())),
                onfocus: move |_| on_focus_change.call(true),
                onblur: move |_| on_focus_change.call(false),
                class: button_class,
                span { class: ICON_TILE, {icon_of(prompt.icon)} }
                span { class: "flex h-full min-w-0 flex-1 flex-col gap-1",
                    span { class: "line-clamp-3 text-sm leading-5 font-medium", "{prompt.prompt}" }
                    span { class: "text-muted-foreground mt-auto truncate text-xs", "{prompt.hint}" }
                }
            }
        }
    }
}

/// A deck of suggested prompts: the front card is used with a press or
/// Enter, and a throw or an arrow key sends it away to show the next one.
#[component]
fn PromptDeck(
    prompts: &'static [DeckPrompt],
    on_pick: Callback<DeckPrompt>,
    handle: DeckHandle,
    /// Shows the front card held down, for a demonstration that presses it.
    is_front_pressed: bool,
    /// Putting the deck back to its first state: change this number.
    reset_token: u32,
    /// A demonstration is not read aloud.
    is_demonstrating: bool,
) -> Element {
    let mut index = use_signal(|| 0_usize);
    let mut sides = use_signal(HashMap::<&'static str, DeckSide>::new);
    let mut notice = use_signal(String::new);
    let mut is_live = use_signal(|| false);
    let mut card_buttons =
        use_hook(|| CopyValue::new(HashMap::<&'static str, Rc<MountedData>>::new()));
    let mut card_focus = use_hook(|| CopyValue::new(false));
    let mut should_focus_front = use_hook(|| CopyValue::new(false));
    let mut seen_token = use_hook(|| CopyValue::new(reset_token));
    let should_reduce_motion = use_prefers_reduced_motion();
    let glide = spring_of(should_reduce_motion());
    let current = index();
    let count = prompts.len();
    let is_empty = current >= count;
    let is_at_start = current == 0;
    let next_shown = current + 1;
    let shown = next_shown.min(count);
    let shown_value = shown as f64;
    let empty = use_presence(is_empty, fade_presence());
    let empty_text = empty_text_of(count);
    let has_prompts = count > 0;
    // Effects run once the page has the render, and never on the server.
    use_effect(move || is_live.set(true));
    let follow_token = use_reactive((&reset_token,), move |(token,)| {
        let is_seen = *seen_token.peek() == token;
        if is_seen {
            return;
        }
        seen_token.set(token);
        index.set(0);
    });
    use_effect(follow_token);
    // The new front card takes the focus; once every card has left, "Show
    // them again" takes it as it mounts.
    use_effect(move || {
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
    });
    let register = use_callback(move |(id, button): (&'static str, Rc<MountedData>)| {
        card_buttons.with_mut(|all| {
            all.insert(id, button);
        });
    });
    let note_card_focus = use_callback(move |is_focused: bool| card_focus.set(is_focused));
    let take_empty_focus = move |event: MountedEvent| {
        let should_focus = *should_focus_front.peek();
        if !should_focus {
            return;
        }
        should_focus_front.set(false);
        focus(Some(event.data()));
    };
    let dismiss_front = use_callback(move |side: DeckSide| {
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
    });
    let mut previous = move || {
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
    };
    let mut show_again = move || {
        index.set(0);
        notice.set("The ideas are back".to_string());
    };
    let pick = use_callback(move |()| {
        let front_index = *index.peek();
        let Some(front) = prompts.get(front_index).copied() else {
            return;
        };
        notice.set(format!("Using: {}", front.prompt));
        on_pick.call(front);
    });
    let next = use_callback(move |()| dismiss_front.call(DeckSide::Right));
    let mut kept = handle.actions;
    kept.set(Some(DeckActions { next, pick }));
    let handle_keys = move |event: KeyboardEvent| {
        let modifiers = event.modifiers();
        let is_meta = modifiers.meta();
        let is_control = modifiers.ctrl();
        let is_alt = modifiers.alt();
        let is_command = is_meta || is_control;
        let has_modifier = is_command || is_alt;
        if has_modifier {
            return;
        }
        match event.key() {
            Key::ArrowRight => {
                event.prevent_default();
                dismiss_front.call(DeckSide::Right);
            }
            Key::ArrowLeft => {
                event.prevent_default();
                dismiss_front.call(DeckSide::Left);
            }
            _ => {}
        }
    };
    let all_sides = sides();
    let is_live_now = is_live();
    let notice_text = notice();
    let message = spoken_unless(is_demonstrating, &notice_text).to_string();
    let empty_class = format!("{EMPTY_CARD} {CARD_HEIGHT}");
    rsx! {
        div {
            class: "@container flex w-full flex-col gap-3",
            onkeydown: handle_keys,
            div {
                role: "group",
                aria_label: "Suggested prompts",
                class: "relative -mx-2 h-[calc(7rem+12px)] overflow-x-clip",
                for (position, prompt) in prompts.iter().enumerate() {
                    DeckCard {
                        key: "{prompt.id}",
                        prompt: *prompt,
                        rank: rank_of(position, current),
                        side: side_in(&all_sides, prompt.id),
                        is_pressed: is_front_pressed,
                        glide,
                        is_live: is_live_now,
                        on_dismiss: dismiss_front,
                        on_pick: pick,
                        on_button_mounted: register,
                        on_focus_change: note_card_focus,
                    }
                }
                if empty.is_mounted() {
                    div {
                        class: empty_class,
                        style: empty.style(),
                        "data-ndekoui-presence": empty.mark(),
                        onmounted: move |event| empty.on_mounted(event),
                        p { class: "text-muted-foreground text-[13px]", "{empty_text}" }
                        if has_prompts {
                            Button {
                                variant: ButtonVariant::Outline,
                                size: ButtonSize::Sm,
                                "data-deck-empty": "",
                                onclick: move |_| show_again(),
                                onmounted: take_empty_focus,
                                RotateCcwIcon {}
                                "Show them again"
                            }
                        }
                    }
                }
            }
            div { class: "flex h-7 items-center justify-between gap-3 px-1",
                p { class: "text-muted-foreground flex items-baseline gap-1 text-xs",
                    MotionNumber { value: shown_value }
                    " of {count}"
                }
                Button {
                    variant: ButtonVariant::Ghost,
                    size: ButtonSize::Sm,
                    disabled: is_at_start,
                    focusable_when_disabled: true,
                    onclick: move |_| previous(),
                    class: "text-muted-foreground",
                    UndoIcon {}
                    "Back"
                }
            }
            p { class: "text-muted-foreground hidden items-center gap-1 px-1 text-xs @sm:flex",
                Kbd { "←" }
                Kbd { "→" }
                " send a card away, "
                Kbd { "Enter" }
                " uses it"
            }
            LiveRegion { message }
        }
    }
}

/// The field the picked idea is typed into.
#[component]
fn TypedComposer(
    value: String,
    on_value_change: Callback<String>,
    on_send: Callback<()>,
) -> Element {
    let has_text = has_text_of(&value);
    let autosize = use_autosize(&value, MAX_FIELD_HEIGHT);
    rsx! {
        div { class: COMPOSER,
            Textarea {
                value,
                on_value_change: move |text: String| on_value_change.call(text),
                class: FIELD,
                rows: "1",
                aria_label: "Message",
                placeholder: "Pick an idea or write your own",
                "data-ndekoui-autosize": autosize.mark(),
                onmounted: move |_| autosize.on_mounted(),
            }
            Button {
                size: ButtonSize::Icon,
                aria_label: "Send",
                disabled: !has_text,
                focusable_when_disabled: true,
                onclick: move |_| on_send.call(()),
                ArrowUpIcon {}
            }
        }
    }
}

/// A deck of prompt ideas over a composer: a card thrown aside shows the
/// next idea, and the picked one is typed into the field.
#[component]
pub fn Prompt11() -> Element {
    let mut round = use_signal(|| 0_u32);
    let mut draft = use_signal(String::new);
    let mut job = use_signal(|| None::<String>);
    let deck = use_deck_handle();
    let (pressed, press) = use_press::<DemoPress>();
    use_cleanup_effect(move || {
        let Some(text) = job() else {
            return;
        };
        let total = text.chars().count();
        let mut length = 0_usize;
        let running = Rc::new(Cell::new(None::<Timer>));
        let own_timer = running.clone();
        let type_next = move || {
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
        };
        let interval = start_interval(type_next, TYPE_MS);
        running.set(Some(interval));
        on_cleanup(move || interval.clear());
    });
    let take_idea = use_callback(move |prompt: DeckPrompt| {
        let text = prompt.prompt.to_string();
        job.set(Some(text));
    });
    let edit_draft = use_callback(move |text: String| {
        job.set(None);
        draft.set(text);
    });
    let send_draft = use_callback(move |()| {
        job.set(None);
        draft.set(String::new());
    });
    let steps = vec![
        AutoplayStep::new(1800.0, move || deck.next()),
        AutoplayStep::new(1600.0, move || deck.next()),
        AutoplayStep::new(1500.0, move || press.call(DemoPress::Front)),
        AutoplayStep::new(PRESS_LEAD, move || deck.pick()),
        AutoplayStep::new(3600.0, hold),
    ];
    let options = AutoplayOptions::new().loop_after(1600.0).on_reset(move || {
        job.set(None);
        draft.set(String::new());
        round.with_mut(|current| *current += 1);
    });
    let autoplay = use_autoplay(steps, options);
    let kept = use_kept_height();
    let is_front_pressed = pressed() == Some(DemoPress::Front);
    let is_demonstrating = autoplay.is_autoplaying();
    let reset_token = round();
    let typed = draft();

    rsx! {
        div {
            class: "flex min-h-[17rem] w-full max-w-[28rem] flex-col gap-3",
            "data-ndekoui-autoplay": autoplay.mark(),
            "data-ndekoui-kept-height": kept.mark(),
            onmounted: move |event: MountedEvent| {
                autoplay.on_mounted(event.clone());
                kept.on_mounted(event);
            },
            PromptDeck {
                prompts: PROMPTS,
                on_pick: take_idea,
                handle: deck,
                is_front_pressed,
                reset_token,
                is_demonstrating,
            }
            TypedComposer {
                value: typed,
                on_value_change: edit_draft,
                on_send: send_draft,
            }
        }
    }
}

/// The parts this component shares with others of its category.
pub mod parts;
