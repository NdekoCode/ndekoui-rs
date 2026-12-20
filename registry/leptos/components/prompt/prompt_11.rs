use std::cell::Cell;
use std::collections::HashMap;
use std::rc::Rc;

use leptos::ev;
use leptos::html::Div;
use leptos::prelude::*;
use leptos::wasm_bindgen::JsCast;
use leptos::web_sys::HtmlElement;
use ndekoui_leptos::effect::{Timer, start_interval, start_timeout};
use ndekoui_leptos::icons::{
    ArrowUpIcon, CodeIcon, FileTextIcon, LanguagesIcon, LightbulbIcon, RotateCcwIcon, UndoIcon,
};
use ndekoui_leptos::motion::{
    BoxSides, DragDirection, DragElastic, DragLimits, DragOptions, PanInfo, Point, Transition,
    use_drag, use_presence,
};
use ndekoui_leptos::{cn, use_prefers_reduced_motion};

use super::parts::use_autosize::use_autosize;
use crate::components::core::motion_number::MotionNumber;
use crate::components::hooks::use_autoplay::{AutoplayOptions, AutoplayStep, use_autoplay};
use crate::components::hooks::use_kept_height::use_kept_height;
use crate::components::lib::demonstration::{PRESS_LEAD_MS, hold, spoken_unless, use_press};
use crate::components::lib::motion_presets::{fade_presence, spring_of};
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::components::ui::kbd::Kbd;
use crate::components::ui::live_region::LiveRegion;
use crate::components::ui::textarea::Textarea;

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

const DECK_CARD: &str = "[data-deck-card]";

const DECK_EMPTY: &str = "[data-deck-empty]";

const EVERY_IDEA: &str = "That was every idea";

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

#[derive(Clone, Copy)]
struct DeckActions {
    next: Callback<()>,
    pick: Callback<()>,
}

/// Sends the front card away and uses it from outside, for a
/// demonstration.
#[derive(Clone, Copy)]
struct DeckHandle {
    actions: StoredValue<Option<DeckActions>>,
}

impl Default for DeckHandle {
    fn default() -> Self {
        Self {
            actions: StoredValue::new(None),
        }
    }
}

impl DeckHandle {
    /// Sends the front card away to the right, as Right does.
    fn next(&self) {
        let Some(actions) = self.actions.get_value() else {
            return;
        };
        actions.next.run(());
    }

    /// Uses the front card, as pressing it does.
    fn pick(&self) {
        let Some(actions) = self.actions.get_value() else {
            return;
        };
        actions.pick.run(());
    }
}

fn icon_of(icon: DeckIcon) -> AnyView {
    match icon {
        DeckIcon::FileText => view! { <FileTextIcon /> }.into_any(),
        DeckIcon::Languages => view! { <LanguagesIcon /> }.into_any(),
        DeckIcon::Code => view! { <CodeIcon /> }.into_any(),
        DeckIcon::Lightbulb => view! { <LightbulbIcon /> }.into_any(),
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
        return "none".to_string();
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

/// What motion renders on the card a press drags, the front one.
fn drag_style_of(is_front: bool, value: &'static str) -> Option<&'static str> {
    is_front.then_some(value)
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

fn has_modifier_of(event: &ev::KeyboardEvent) -> bool {
    let is_meta = event.meta_key();
    let is_control = event.ctrl_key();
    let is_alt = event.alt_key();
    let is_command = is_meta || is_control;
    is_command || is_alt
}

/// Whether the focus is on a card, so the next front card takes it.
fn is_card_focused() -> bool {
    let active = document().active_element();
    let Some(active) = active else {
        return false;
    };
    let matched = active.matches(DECK_CARD);
    matched.unwrap_or(false)
}

/// The card at `index`, or "Show them again" once every card has left.
fn front_target_of(root: &HtmlElement, index: usize) -> Option<HtmlElement> {
    let cards = root.query_selector_all(DECK_CARD).ok()?;
    let position = u32::try_from(index).ok()?;
    let card = cards.item(position);
    if let Some(card) = card {
        return card.dyn_into::<HtmlElement>().ok();
    }
    let empty = root.query_selector(DECK_EMPTY).ok().flatten()?;
    empty.dyn_into::<HtmlElement>().ok()
}

/// Gives the focus to the new front card once the page has drawn it
/// without `inert`.
fn focus_front(root: NodeRef<Div>, index: usize) {
    request_animation_frame(move || {
        let Some(root) = root.get_untracked() else {
            return;
        };
        let Some(target) = front_target_of(&root, index) else {
            return;
        };
        let _ = target.focus();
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
    rank: Signal<isize>,
    side: Signal<DeckSide>,
    is_pressed: Signal<bool>,
    glide: Signal<Transition>,
    is_live: Signal<bool>,
    on_dismiss: Callback<DeckSide>,
    on_pick: Callback<()>,
) -> impl IntoView {
    let was_dragged = StoredValue::new(false);
    let is_front = Memo::new(move |_| rank.get() == 0);
    let pose = Memo::new(move |_| pose_of(rank.get(), side.get()));
    let direction = Signal::derive(move || drag_of(is_front.get()));
    let start_drag = Callback::new(move |_: PanInfo| was_dragged.set_value(true));
    let end_drag = Callback::new(move |info: PanInfo| {
        let forget = move || was_dragged.set_value(false);
        start_timeout(forget, 0);
        if !should_leave(&info) {
            return;
        }
        let side = side_of(info.offset.x, info.velocity.x);
        on_dismiss.run(side);
    });
    let drag = use_drag(DragOptions {
        limits: held_in_place(),
        elastic: DragElastic::Uniform(DRAG_ELASTIC),
        on_start: Some(start_drag),
        on_end: Some(end_drag),
        ..DragOptions::new(direction)
    });
    // The card leaves or comes back along x with the deck's spring, from
    // where the drag let it go and with its speed, as `animate` moves the
    // `x` the drag moves.
    Effect::new(move |previous: Option<f64>| {
        let target = pose.get().x;
        let has_moved = previous.is_some_and(|previous| previous != target);
        if has_moved {
            let point = Point { x: target, y: 0.0 };
            drag.animate_to(point, glide.get_untracked());
        }
        target
    });
    let pick = move |_: ev::MouseEvent| {
        if was_dragged.get_value() {
            return;
        }
        on_pick.run(());
    };
    let card_class = move || {
        let tone = front_tone_of(is_front.get());
        cn(&[CARD_BASE, CARD_HEIGHT, CARD_SURFACE, tone])
    };
    let button_class = move || {
        let is_shown_pressed = is_pressed.get() && is_front.get();
        cn(&[CARD_BUTTON, pressed_tone_of(is_shown_pressed)])
    };
    view! {
        <div
            node_ref=drag.node()
            inert=move || !is_front.get()
            draggable=move || drag_style_of(is_front.get(), "false")
            style:z-index=move || z_index_of(rank.get())
            style:opacity=move || opacity_of(pose.get())
            style:transform=move || transform_of(pose.get())
            style:-webkit-touch-callout=move || drag_style_of(is_front.get(), "none")
            style:-webkit-user-select=move || drag_style_of(is_front.get(), "none")
            style:user-select=move || drag_style_of(is_front.get(), "none")
            style:touch-action=move || drag_style_of(is_front.get(), "pan-y")
            style:rotate=move || rotate_of(drag.offset().x)
            style:transition=move || pose_transition_of(is_live.get(), glide.get())
            class=card_class
        >
            <button
                type="button"
                data-deck-card=""
                tabindex=move || tab_index_of(is_front.get())
                on:click=pick
                class=button_class
            >
                <span class=ICON_TILE>{icon_of(prompt.icon)}</span>
                <span class="flex h-full min-w-0 flex-1 flex-col gap-1">
                    <span class="line-clamp-3 text-sm leading-5 font-medium">{prompt.prompt}</span>
                    <span class="text-muted-foreground mt-auto truncate text-xs">{prompt.hint}</span>
                </span>
            </button>
        </div>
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
    is_front_pressed: Signal<bool>,
    /// Putting the deck back to its first state: change this number.
    reset_token: Signal<u32>,
    /// A demonstration is not read aloud.
    is_demonstrating: Signal<bool>,
) -> impl IntoView {
    let index = RwSignal::new(0_usize);
    let sides = RwSignal::new(HashMap::<&'static str, DeckSide>::new());
    let notice = RwSignal::new(String::new());
    let is_live = RwSignal::new(false);
    let root_ref = NodeRef::<Div>::new();
    let should_focus_front = StoredValue::new(false);
    let should_reduce_motion = use_prefers_reduced_motion();
    let glide = Signal::derive(move || spring_of(should_reduce_motion.get()));
    let count = prompts.len();
    let is_empty = Signal::derive(move || index.get() >= count);
    let is_at_start = Signal::derive(move || index.get() == 0);
    let shown = Signal::derive(move || {
        let next = index.get() + 1;
        let shown = next.min(count);
        shown as f64
    });
    let empty = use_presence(is_empty, fade_presence());
    let empty_text = empty_text_of(count);
    let has_prompts = count > 0;
    // Effects run after mount, and never on the server.
    Effect::new(move |_| is_live.set(true));
    Effect::new(move |previous: Option<u32>| {
        let token = reset_token.get();
        let has_changed = previous.is_some_and(|previous| previous != token);
        if has_changed {
            index.set(0);
        }
        token
    });
    Effect::new(move |_| {
        let current = index.get();
        let should_focus = should_focus_front.get_value();
        if !should_focus {
            return;
        }
        should_focus_front.set_value(false);
        focus_front(root_ref, current);
    });
    let dismiss_front = Callback::new(move |side: DeckSide| {
        let current = index.get_untracked();
        let Some(front) = prompts.get(current) else {
            return;
        };
        should_focus_front.set_value(is_card_focused());
        sides.update(|all| {
            all.insert(front.id, side);
        });
        index.set(current + 1);
        let following = prompts.get(current + 1);
        notice.set(dismiss_notice_of(following));
    });
    let previous = move || {
        let current = index.get_untracked();
        if current == 0 {
            return;
        }
        let back_index = current - 1;
        let Some(back) = prompts.get(back_index) else {
            return;
        };
        should_focus_front.set_value(is_card_focused());
        index.set(back_index);
        notice.set(format!("Back to: {}", back.prompt));
    };
    let show_again = move || {
        index.set(0);
        notice.set("The ideas are back".to_string());
    };
    let pick = Callback::new(move |()| {
        let current = index.get_untracked();
        let Some(front) = prompts.get(current).copied() else {
            return;
        };
        notice.set(format!("Using: {}", front.prompt));
        on_pick.run(front);
    });
    let actions = DeckActions {
        next: Callback::new(move |()| dismiss_front.run(DeckSide::Right)),
        pick,
    };
    handle.actions.set_value(Some(actions));
    let handle_keys = move |event: ev::KeyboardEvent| {
        if has_modifier_of(&event) {
            return;
        }
        let key = event.key();
        if key == "ArrowRight" {
            event.prevent_default();
            dismiss_front.run(DeckSide::Right);
            return;
        }
        if key == "ArrowLeft" {
            event.prevent_default();
            dismiss_front.run(DeckSide::Left);
        }
    };
    let message = Signal::derive(move || {
        let text = notice.get();
        spoken_unless(is_demonstrating.get(), &text).to_string()
    });
    let cards = move || {
        prompts
            .iter()
            .enumerate()
            .map(|(position, prompt)| {
                let prompt = *prompt;
                let rank = Signal::derive(move || rank_of(position, index.get()));
                let side = Signal::derive(move || sides.with(|all| side_in(all, prompt.id)));
                view! {
                    <DeckCard
                        prompt=prompt
                        rank=rank
                        side=side
                        is_pressed=is_front_pressed
                        glide=glide
                        is_live=is_live.into()
                        on_dismiss=dismiss_front
                        on_pick=pick
                    />
                }
            })
            .collect_view()
    };
    view! {
        <div node_ref=root_ref on:keydown=handle_keys class="@container flex w-full flex-col gap-3">
            <div
                role="group"
                aria-label="Suggested prompts"
                class="relative -mx-2 h-[calc(7rem+12px)] overflow-x-clip"
            >
                {cards}
                <Show when=move || empty.is_mounted()>
                    <div
                        class=format!("{EMPTY_CARD} {CARD_HEIGHT}")
                        style=move || empty.style()
                        node_ref=empty.node()
                    >
                        <p class="text-muted-foreground text-[13px]">{empty_text}</p>
                        {has_prompts
                            .then(|| {
                                view! {
                                    <Button
                                        variant=ButtonVariant::Outline
                                        size=ButtonSize::Sm
                                        attr:data-deck-empty=""
                                        on_click=move |_| show_again()
                                    >
                                        <RotateCcwIcon />
                                        "Show them again"
                                    </Button>
                                }
                            })}
                    </div>
                </Show>
            </div>
            <div class="flex h-7 items-center justify-between gap-3 px-1">
                <p class="text-muted-foreground flex items-baseline gap-1 text-xs">
                    <MotionNumber value=shown />
                    " of "
                    {count}
                </p>
                <Button
                    variant=ButtonVariant::Ghost
                    size=ButtonSize::Sm
                    disabled=is_at_start
                    focusable_when_disabled=true
                    on_click=move |_| previous()
                    class="text-muted-foreground"
                >
                    <UndoIcon />
                    "Back"
                </Button>
            </div>
            <p class="text-muted-foreground hidden items-center gap-1 px-1 text-xs @sm:flex">
                <Kbd>"←"</Kbd>
                <Kbd>"→"</Kbd>
                " send a card away, "
                <Kbd>"Enter"</Kbd>
                " uses it"
            </p>
            <LiveRegion message=message />
        </div>
    }
}

/// The field the picked idea is typed into.
#[component]
fn TypedComposer(
    value: Signal<String>,
    on_value_change: Callback<String>,
    on_send: Callback<()>,
) -> impl IntoView {
    let shell_ref = NodeRef::<Div>::new();
    let is_send_disabled = Signal::derive(move || {
        let has_text = value.with(|text| has_text_of(text));
        !has_text
    });
    use_autosize(shell_ref, value, MAX_FIELD_HEIGHT);
    view! {
        <div node_ref=shell_ref class=COMPOSER>
            <Textarea
                value=value
                on_value_change=on_value_change
                attr:rows="1"
                attr:aria-label="Message"
                attr:placeholder="Pick an idea or write your own"
                class=FIELD
            />
            <Button
                size=ButtonSize::Icon
                attr:aria-label="Send"
                disabled=is_send_disabled
                focusable_when_disabled=true
                on_click=move |_| on_send.run(())
            >
                <ArrowUpIcon />
            </Button>
        </div>
    }
}

/// A deck of prompt ideas over a composer: a card thrown aside shows the
/// next idea, and the picked one is typed into the field.
#[component]
pub fn Prompt11() -> impl IntoView {
    let round = RwSignal::new(0_u32);
    let draft = RwSignal::new(String::new());
    let job = RwSignal::new(None::<String>);
    let deck = DeckHandle::default();
    let (pressed, press) = use_press::<DemoPress>();
    let is_front_pressed = Signal::derive(move || pressed.get() == Some(DemoPress::Front));
    // Effects run after mount, and never on the server.
    Effect::new(move |_| {
        let Some(text) = job.get() else {
            return;
        };
        let total = text.chars().count();
        let length = Rc::new(Cell::new(0_usize));
        let running = Rc::new(Cell::new(None::<Timer>));
        let own_timer = running.clone();
        let type_next = move || {
            let next = length.get() + 1;
            length.set(next);
            let typed = prefix_of(&text, next);
            draft.set(typed);
            let is_done = next >= total;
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
    let reset_demo = move || {
        job.set(None);
        draft.set(String::new());
        round.update(|current| *current += 1);
    };
    let take_idea = Callback::new(move |prompt: DeckPrompt| {
        let text = prompt.prompt.to_string();
        job.set(Some(text));
    });
    let edit_draft = Callback::new(move |text: String| {
        job.set(None);
        draft.set(text);
    });
    let send_draft = Callback::new(move |()| {
        job.set(None);
        draft.set(String::new());
    });
    let steps = vec![
        AutoplayStep::new(1800.0, move || deck.next()),
        AutoplayStep::new(1600.0, move || deck.next()),
        AutoplayStep::new(1500.0, move || press.run(DemoPress::Front)),
        AutoplayStep::new(PRESS_LEAD, move || deck.pick()),
        AutoplayStep::new(3600.0, hold),
    ];
    let options = AutoplayOptions::new()
        .loop_after(1600.0)
        .on_reset(reset_demo);
    let demo = use_autoplay::<Div>(steps, options);
    use_kept_height(demo.node_ref);
    let draft_text = Signal::derive(move || draft.get());
    let reset_token = Signal::derive(move || round.get());
    view! {
        <div node_ref=demo.node_ref class="flex min-h-[17rem] w-full max-w-[28rem] flex-col gap-3">
            <PromptDeck
                prompts=PROMPTS
                on_pick=take_idea
                handle=deck
                is_front_pressed=is_front_pressed
                reset_token=reset_token
                is_demonstrating=demo.is_autoplaying
            />
            <TypedComposer value=draft_text on_value_change=edit_draft on_send=send_draft />
        </div>
    }
}
