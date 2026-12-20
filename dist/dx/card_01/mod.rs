use dioxus::prelude::*;
use ndekoui_dioxus::icons::{BookmarkIcon, CheckIcon, ChevronLeftIcon, ChevronRightIcon};
use ndekoui_dioxus::{cn, use_id};

use crate::components::use_autoplay::{AutoplayOptions, AutoplayStep};
use crate::components::demonstration::{
    PRESS_LEAD_MS, pressed_quiet_of, spoken_unless, use_press,
};
use crate::components::recipes::FOCUS_RING;
use crate::components::avatar::Avatar;
use crate::components::button::{Button, ButtonSize, ButtonVariant};
use crate::components::chat_motion::Swap;
use crate::components::company_mark::{CompanyMark, CompanyMarkSize};
use crate::components::live_region::LiveRegion;

use self::parts::deck::{Deck, depth_of, use_deck};
use self::parts::keys::{hold_focus_outside_cards, side_step_of};
use self::parts::people::{AMARA, INGRID, JONAS, MEI, Person, RAFAEL};
use self::parts::use_card_demo::use_card_demo;

const LAST_LAYER: usize = 2;

const PEEK_PX: i32 = 10;

const SCALE_STEP: f64 = 0.05;

const DROP_PX: i32 = 44;

const DROP_TILT_DEG: i32 = 3;

const LEAVE_MS: u64 = 240;

const PRESS_LEAD: f64 = PRESS_LEAD_MS as f64;

const CARD: &str = "bg-card hairline-ring ring-border absolute inset-x-0 bottom-0 flex h-36 origin-top flex-col justify-between rounded-xl p-4 shadow-[0_1px_2px_rgb(0_0_0/0.04)] ease-(--ease-out-strong)";

const FRONT: &str = "cursor-pointer hover:ring-foreground/25";

const TRAVELLING: &str = "transition-[transform,opacity] duration-300";

const PLACED: &str = "transition-none";

const STACK: &str = "flex w-full flex-col gap-3 rounded-xl";

const EMPTY: &str = "hairline-border border-foreground/20 text-muted-foreground flex h-36 w-full items-center justify-center rounded-xl border-dashed text-[13px]";

/// The control a demonstration holds down before it acts.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ContactStackPress {
    Save,
    Next,
}

#[derive(Clone, Copy)]
struct StackActions {
    deck: Deck,
    toggle_saved: Callback<()>,
}

/// Turns the stack or saves from outside, for a demonstration or a
/// shortcut of the page.
#[derive(Clone, Copy, PartialEq)]
pub struct ContactStackHandle {
    actions: CopyValue<Option<StackActions>>,
}

impl ContactStackHandle {
    /// The front card leaves to the back.
    pub fn next(&self) {
        let Some(actions) = self.actions.cloned() else {
            return;
        };
        actions.deck.next();
    }

    /// Saves the front contact, or lets it go.
    pub fn toggle_saved(&self) {
        let Some(actions) = self.actions.cloned() else {
            return;
        };
        actions.toggle_saved.call(());
    }
}

/// A handle for a contact stack, kept for the life of the component.
fn use_contact_stack_handle() -> ContactStackHandle {
    let actions = use_hook(|| CopyValue::new(None));
    ContactStackHandle { actions }
}

fn transform_of(offset_y: i32, scale: f64, tilt: i32) -> String {
    format!("translateY({offset_y}px) scale({scale}) rotate({tilt}deg)")
}

fn opacity_of(is_shown: bool) -> u8 {
    if is_shown {
        return 1;
    }
    0
}

/// The front card sits lowest and largest; each card behind it shows a
/// strip above it, and the fourth is hidden.
fn placement_of(depth: usize, is_out: bool, count: usize) -> String {
    if is_out {
        let dropped = transform_of(DROP_PX, 1.0, DROP_TILT_DEG);
        let above_all = count + 1;
        return format!("transform:{dropped};opacity:0;z-index:{above_all}");
    }
    let layer = depth.min(LAST_LAYER);
    let layer_number = layer as i32;
    let lift = layer_number * -PEEK_PX;
    let layer_share = layer as f64;
    let shrink = layer_share * SCALE_STEP;
    let scale = 1.0 - shrink;
    let is_shown = depth <= LAST_LAYER;
    let stack_order = count - depth;
    let transform = transform_of(lift, scale, 0);
    let opacity = opacity_of(is_shown);
    format!("transform:{transform};opacity:{opacity};z-index:{stack_order}")
}

fn travel_of(is_placed: bool) -> &'static str {
    if is_placed {
        return PLACED;
    }
    TRAVELLING
}

fn front_of(answers_press: bool) -> &'static str {
    if answers_press {
        return FRONT;
    }
    ""
}

/// Dioxus writes `inert="false"` for `false`, which the browser reads as
/// inert too, so the front card has no attribute at all.
fn inert_of(is_front: bool) -> Option<bool> {
    if is_front {
        return None;
    }
    Some(true)
}

fn save_label_of(is_saved: bool) -> &'static str {
    if is_saved {
        return "Saved";
    }
    "Save"
}

fn is_saved_in(saved_ids: &[String], contact_id: &str) -> bool {
    saved_ids.iter().any(|saved_id| saved_id == contact_id)
}

/// Where one card of the stack stands in this render.
struct CardPlace {
    contact: Person,
    placement: String,
    is_front: bool,
    is_placed: bool,
    is_saved: bool,
    is_save_pressed: bool,
}

/// One contact of the stack, placed by its depth in the deck.
#[component]
fn ContactCard(
    contact: Person,
    placement: String,
    is_front: bool,
    /// The card takes its pose at once, to travel from there next.
    is_placed: bool,
    can_turn: bool,
    is_saved: bool,
    is_save_pressed: bool,
    on_saved_change: EventHandler<(String, bool)>,
    on_turn: EventHandler<()>,
) -> Element {
    let save_label = save_label_of(is_saved);
    let answers_press = is_front && can_turn;
    let travel = travel_of(is_placed);
    let front = front_of(answers_press);
    let classes = cn(&[CARD, travel, front]);
    let is_behind = !is_front;
    let inert = inert_of(is_front);
    let pressed = pressed_quiet_of(is_save_pressed);
    let save_class = cn(&["w-[4.75rem]", pressed]);
    let toggle = move |event: MouseEvent| {
        // The press stays on Save: the card under it does not turn.
        event.stop_propagation();
        let contact_id = contact.id.to_string();
        on_saved_change.call((contact_id, !is_saved));
    };
    rsx! {
        li {
            style: placement,
            inert,
            "aria-hidden": "{is_behind}",
            onclick: move |_| on_turn.call(()),
            class: classes,
            div { class: "flex items-center gap-3",
                Avatar { seed: contact.name, class: "size-10" }
                div { class: "min-w-0",
                    p { class: "truncate text-sm font-medium", "{contact.name}" }
                    p { class: "text-muted-foreground truncate text-xs", "{contact.role}" }
                }
            }
            div { class: "flex items-center justify-between gap-3",
                p { class: "flex min-w-0 items-center gap-1.5 text-xs",
                    CompanyMark { seed: contact.company, size: CompanyMarkSize::Sm }
                    span { class: "truncate", "{contact.company}" }
                }
                Button {
                    r#type: "button",
                    size: ButtonSize::Sm,
                    variant: ButtonVariant::Outline,
                    aria_pressed: "{is_saved}",
                    onclick: toggle,
                    class: save_class,
                    Swap { swap_key: save_label,
                        if is_saved {
                            CheckIcon { class: "size-3.5" }
                        }
                        if !is_saved {
                            BookmarkIcon { class: "size-3.5" }
                        }
                    }
                    "{save_label}"
                }
            }
        }
    }
}

/// A stack of contact cards: the front one sits lowest and largest, the
/// next two peek above it. A press on the front card or Next sends it to
/// the back; Save keeps the contact.
#[component]
fn ContactStack(
    contacts: Vec<Person>,
    saved_ids: Vec<String>,
    on_saved_change: EventHandler<(String, bool)>,
    /// Turns the stack or saves from outside.
    handle: Option<ContactStackHandle>,
    /// Shows Save or Next held down, for a demonstration that presses it.
    pressed: Option<ContactStackPress>,
    /// Keeps the live region quiet while a demonstration turns the stack.
    #[props(default)]
    is_silent: bool,
) -> Element {
    let hint_id = use_id();
    let count = contacts.len();
    let deck = use_deck(count, LEAVE_MS);
    let can_turn = count > 1;
    let front = deck.front();
    let front_contact = contacts.get(front).copied();
    let saved_now = saved_ids.clone();
    let toggle_front_saved = use_callback(move |_: ()| {
        let Some(contact) = front_contact else {
            return;
        };
        let is_saved = is_saved_in(&saved_now, contact.id);
        let contact_id = contact.id.to_string();
        on_saved_change.call((contact_id, !is_saved));
    });
    if let Some(handle) = handle {
        let mut kept = handle.actions;
        let actions = StackActions {
            deck,
            toggle_saved: toggle_front_saved,
        };
        kept.set(Some(actions));
    }
    let Some(shown) = front_contact else {
        return rsx! {
            p { class: EMPTY, "No contacts yet" }
        };
    };
    let group_selector = format!("[aria-describedby=\"{hint_id}\"]");
    let turn_with_keys = move |event: KeyboardEvent| {
        let key = event.key();
        let step = side_step_of(&key);
        if step == 0 {
            return;
        }
        event.prevent_default();
        hold_focus_outside_cards(&group_selector);
        if step == 1 {
            deck.next();
            return;
        }
        deck.previous();
    };
    let position = front + 1;
    let announcement = format!(
        "{}, {} at {}, {position} of {count}",
        shown.name, shown.role, shown.company
    );
    let message = spoken_unless(is_silent, &announcement).to_string();
    let is_save_down = pressed == Some(ContactStackPress::Save);
    let is_next_down = pressed == Some(ContactStackPress::Next);
    let out = deck.out();
    let is_returning = deck.is_returning();
    let mut places = Vec::new();
    for (index, contact) in contacts.iter().copied().enumerate() {
        let depth = depth_of(index, front, count);
        let is_out = out == Some(index);
        let is_front = depth == 0;
        let is_placed = is_out && is_returning;
        let placement = placement_of(depth, is_out, count);
        let is_saved = is_saved_in(&saved_ids, contact.id);
        let is_save_pressed = is_front && is_save_down;
        let place = CardPlace {
            contact,
            placement,
            is_front,
            is_placed,
            is_saved,
            is_save_pressed,
        };
        places.push(place);
    }
    let next_pressed = pressed_quiet_of(is_next_down);
    let next_class = cn(&["text-muted-foreground", next_pressed]);
    let group_class = cn(&[STACK, FOCUS_RING]);
    let described_by = hint_id.clone();
    rsx! {
        div {
            role: "group",
            "aria-roledescription": "carousel",
            "aria-label": "Contacts",
            "aria-describedby": described_by,
            tabindex: "0",
            onkeydown: turn_with_keys,
            class: group_class,
            ul { class: "relative h-[10.25rem]",
                for place in places {
                    ContactCard {
                        key: "{place.contact.id}",
                        contact: place.contact,
                        placement: place.placement,
                        is_front: place.is_front,
                        is_placed: place.is_placed,
                        can_turn,
                        is_saved: place.is_saved,
                        is_save_pressed: place.is_save_pressed,
                        on_saved_change,
                        on_turn: move |_| deck.next(),
                    }
                }
            }
            div { class: "flex h-7 items-center justify-between gap-2 ps-1",
                p { class: "text-muted-foreground text-xs tabular-nums", "{position} of {count}" }
                if can_turn {
                    div { class: "flex items-center gap-1",
                        Button {
                            r#type: "button",
                            variant: ButtonVariant::Ghost,
                            size: ButtonSize::IconSm,
                            aria_label: "Previous contact",
                            onclick: move |_| deck.previous(),
                            class: "text-muted-foreground",
                            ChevronLeftIcon {}
                        }
                        Button {
                            r#type: "button",
                            variant: ButtonVariant::Ghost,
                            size: ButtonSize::IconSm,
                            aria_label: "Next contact",
                            onclick: move |_| deck.next(),
                            class: next_class,
                            ChevronRightIcon {}
                        }
                    }
                }
            }
            span { id: hint_id, class: "sr-only", "Left and Right arrows turn the stack" }
            LiveRegion { message }
        }
    }
}

fn contacts() -> Vec<Person> {
    vec![AMARA, JONAS, MEI, RAFAEL, INGRID]
}

/// Keeps `contact_id` among the saved contacts, or lets it go.
fn with_saved(saved_ids: &mut Vec<String>, contact_id: &str, is_saved: bool) {
    saved_ids.retain(|saved_id| saved_id != contact_id);
    if is_saved {
        saved_ids.push(contact_id.to_string());
    }
}

/// A stack of contact cards that turns one card at a time, with Save on
/// each card. The demonstration saves the front contact, then turns the
/// stack.
#[component]
pub fn Card01() -> Element {
    let mut saved_ids = use_signal(Vec::<String>::new);
    let stack = use_contact_stack_handle();
    let (pressed, press) = use_press::<ContactStackPress>();
    let demo = use_card_demo(
        vec![
            AutoplayStep::new(1500.0, move || press.call(ContactStackPress::Save)),
            AutoplayStep::new(PRESS_LEAD, move || stack.toggle_saved()),
            AutoplayStep::new(1200.0, move || press.call(ContactStackPress::Next)),
            AutoplayStep::new(PRESS_LEAD, move || stack.next()),
        ],
        AutoplayOptions::new().loop_after(700.0),
    );
    let change_saved = move |(contact_id, is_saved): (String, bool)| {
        saved_ids.with_mut(|current| with_saved(current, &contact_id, is_saved));
    };
    rsx! {
        div {
            class: "min-h-[12.75rem] w-full max-w-[21rem]",
            "data-ndekoui-autoplay": demo.autoplay_mark(),
            "data-ndekoui-kept-height": demo.kept_mark(),
            onmounted: move |event| demo.on_mounted(event),
            ContactStack {
                contacts: contacts(),
                saved_ids: saved_ids(),
                on_saved_change: change_saved,
                handle: stack,
                pressed: pressed(),
                is_silent: demo.is_autoplaying(),
            }
        }
    }
}

/// The parts this component shares with others of its category.
pub mod parts;
