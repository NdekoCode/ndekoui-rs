use leptos::ev;
use leptos::prelude::*;
use leptos::wasm_bindgen::JsCast;
use leptos::web_sys::HtmlElement;
use ndekoui_leptos::icons::{BookmarkIcon, CheckIcon, ChevronLeftIcon, ChevronRightIcon};
use ndekoui_leptos::{cn, use_id};

use crate::components::hooks::use_autoplay::{AutoplayOptions, AutoplayStep};
use crate::components::lib::demonstration::{
    PRESS_LEAD_MS, pressed_quiet_of, spoken_unless, use_press,
};
use crate::components::lib::recipes::FOCUS_RING;
use crate::components::ui::avatar::Avatar;
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::components::ui::chat_motion::Swap;
use crate::components::ui::company_mark::{CompanyMark, CompanyMarkSize};
use crate::components::ui::live_region::LiveRegion;

use super::parts::deck::{Deck, depth_of, use_deck};
use super::parts::keys::{hold_focus_outside_cards, is_on_control, side_step_of};
use super::parts::people::{AMARA, INGRID, JONAS, MEI, Person, RAFAEL};
use super::parts::use_card_demo::use_card_demo;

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
#[derive(Clone, Copy)]
pub struct ContactStackHandle {
    actions: StoredValue<Option<StackActions>>,
}

impl Default for ContactStackHandle {
    fn default() -> Self {
        Self {
            actions: StoredValue::new(None),
        }
    }
}

impl ContactStackHandle {
    /// The front card leaves to the back.
    pub fn next(&self) {
        let Some(actions) = self.actions.get_value() else {
            return;
        };
        actions.deck.next();
    }

    /// Saves the front contact, or lets it go.
    pub fn toggle_saved(&self) {
        let Some(actions) = self.actions.get_value() else {
            return;
        };
        actions.toggle_saved.run(());
    }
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

fn save_label_of(is_saved: bool) -> &'static str {
    if is_saved {
        return "Saved";
    }
    "Save"
}

fn is_saved_in(saved_ids: &[String], contact_id: &str) -> bool {
    saved_ids.iter().any(|saved_id| saved_id == contact_id)
}

/// One contact of the stack, placed by its depth in the deck.
#[component]
fn ContactCard(
    contact: Person,
    index: usize,
    count: usize,
    deck: Deck,
    is_saved: Signal<bool>,
    is_save_down: Signal<bool>,
    on_toggle_saved: Callback<()>,
) -> impl IntoView {
    let can_turn = count > 1;
    let depth = move || depth_of(index, deck.front(), count);
    let is_out = move || deck.out() == Some(index);
    let is_front = move || depth() == 0;
    let placement = move || placement_of(depth(), is_out(), count);
    let classes = move || {
        let is_placed = is_out() && deck.is_returning();
        let answers_press = is_front() && can_turn;
        let travel = travel_of(is_placed);
        let front = front_of(answers_press);
        cn(&[CARD, travel, front])
    };
    let is_behind = move || !is_front();
    let hidden = move || is_behind().to_string();
    let save_label = move || save_label_of(is_saved.get());
    let swap_key = Signal::derive(move || save_label().to_string());
    let save_class = Signal::derive(move || {
        let is_save_pressed = is_front() && is_save_down.get();
        let pressed = pressed_quiet_of(is_save_pressed);
        cn(&["w-[4.75rem]", pressed])
    });
    let pressed_text = move || is_saved.get().to_string();
    let turn_from_card = move |event: ev::MouseEvent| {
        let target = event.target();
        if is_on_control(target) {
            return;
        }
        deck.next();
    };
    let toggle = Callback::new(move |_: ev::MouseEvent| on_toggle_saved.run(()));
    view! {
        <li
            style=placement
            inert=is_behind
            aria-hidden=hidden
            on:click=turn_from_card
            class=classes
        >
            <div class="flex items-center gap-3">
                <Avatar seed=contact.name class="size-10" />
                <div class="min-w-0">
                    <p class="truncate text-sm font-medium">{contact.name}</p>
                    <p class="text-muted-foreground truncate text-xs">{contact.role}</p>
                </div>
            </div>
            <div class="flex items-center justify-between gap-3">
                <p class="flex min-w-0 items-center gap-1.5 text-xs">
                    <CompanyMark seed=contact.company size=CompanyMarkSize::Sm />
                    <span class="truncate">{contact.company}</span>
                </p>
                <Button
                    r#type="button"
                    size=ButtonSize::Sm
                    variant=ButtonVariant::Outline
                    attr:aria-pressed=pressed_text
                    on_click=toggle
                    class=save_class
                >
                    <Swap swap_key=swap_key>
                        <Show when=move || is_saved.get()>
                            <CheckIcon class="size-3.5" />
                        </Show>
                        <Show when=move || !is_saved.get()>
                            <BookmarkIcon class="size-3.5" />
                        </Show>
                    </Swap>
                    {save_label}
                </Button>
            </div>
        </li>
    }
}

/// A stack of contact cards: the front one sits lowest and largest, the
/// next two peek above it. A press on the front card or Next sends it to
/// the back; Save keeps the contact.
#[component]
fn ContactStack(
    contacts: Vec<Person>,
    #[prop(into)] saved_ids: Signal<Vec<String>>,
    on_saved_change: Callback<(String, bool)>,
    /// Turns the stack or saves from outside.
    #[prop(optional)]
    handle: Option<ContactStackHandle>,
    /// Shows Save or Next held down, for a demonstration that presses it.
    #[prop(into, optional)]
    pressed: Signal<Option<ContactStackPress>>,
    /// Keeps the live region quiet while a demonstration turns the stack.
    #[prop(into, optional)]
    is_silent: Signal<bool>,
) -> impl IntoView {
    let hint_id = use_id();
    let count = contacts.len();
    let deck = use_deck(count, LEAVE_MS);
    let can_turn = count > 1;
    let all = StoredValue::new(contacts);
    let front_contact = move || all.with_value(|people| people.get(deck.front()).copied());
    let is_save_down = Signal::derive(move || pressed.get() == Some(ContactStackPress::Save));
    let toggle_saved = move |contact: Person| {
        let is_saved = saved_ids.with_untracked(|ids| is_saved_in(ids, contact.id));
        let contact_id = contact.id.to_string();
        on_saved_change.run((contact_id, !is_saved));
    };
    let toggle_front_saved = Callback::new(move |_: ()| {
        let front = all.with_value(|people| people.get(deck.front()).copied());
        if let Some(contact) = front {
            toggle_saved(contact);
        }
    });
    if let Some(handle) = handle {
        let actions = StackActions {
            deck,
            toggle_saved: toggle_front_saved,
        };
        handle.actions.set_value(Some(actions));
    }
    if count == 0 {
        return view! { <p class=EMPTY>"No contacts yet"</p> }.into_any();
    }
    let turn_with_keys = move |event: ev::KeyboardEvent| {
        let key = event.key();
        let step = side_step_of(&key);
        if step == 0 {
            return;
        }
        event.prevent_default();
        let current = event.current_target();
        let group = current.and_then(|target| target.dyn_into::<HtmlElement>().ok());
        if let Some(group) = group {
            hold_focus_outside_cards(&group);
        }
        if step == 1 {
            deck.next();
            return;
        }
        deck.previous();
    };
    let position = move || deck.front() + 1;
    let announcement = Signal::derive(move || {
        let Some(contact) = front_contact() else {
            return String::new();
        };
        let place = position();
        let message = format!(
            "{}, {} at {}, {place} of {count}",
            contact.name, contact.role, contact.company
        );
        let silent = is_silent.get();
        spoken_unless(silent, &message).to_string()
    });
    let cards = all
        .get_value()
        .into_iter()
        .enumerate()
        .map(|(index, contact)| {
            let is_saved =
                Signal::derive(move || saved_ids.with(|ids| is_saved_in(ids, contact.id)));
            let on_toggle_saved = Callback::new(move |_: ()| toggle_saved(contact));
            view! {
                <ContactCard
                    contact=contact
                    index=index
                    count=count
                    deck=deck
                    is_saved=is_saved
                    is_save_down=is_save_down
                    on_toggle_saved=on_toggle_saved
                />
            }
        })
        .collect_view();
    let previous = Callback::new(move |_: ev::MouseEvent| deck.previous());
    let next = Callback::new(move |_: ev::MouseEvent| deck.next());
    let next_class = Signal::derive(move || {
        let is_next_down = pressed.get() == Some(ContactStackPress::Next);
        let pressed_class = pressed_quiet_of(is_next_down);
        cn(&["text-muted-foreground", pressed_class])
    });
    let group_class = cn(&[STACK, FOCUS_RING]);
    let described_by = hint_id.clone();
    view! {
        <div
            role="group"
            aria-roledescription="carousel"
            aria-label="Contacts"
            aria-describedby=described_by
            tabindex="0"
            on:keydown=turn_with_keys
            class=group_class
        >
            <ul class="relative h-[10.25rem]">{cards}</ul>
            <div class="flex h-7 items-center justify-between gap-2 ps-1">
                <p class="text-muted-foreground text-xs tabular-nums">
                    {position} " of " {count}
                </p>
                <Show when=move || can_turn>
                    <div class="flex items-center gap-1">
                        <Button
                            r#type="button"
                            variant=ButtonVariant::Ghost
                            size=ButtonSize::IconSm
                            attr:aria-label="Previous contact"
                            on_click=previous
                            class="text-muted-foreground"
                        >
                            <ChevronLeftIcon />
                        </Button>
                        <Button
                            r#type="button"
                            variant=ButtonVariant::Ghost
                            size=ButtonSize::IconSm
                            attr:aria-label="Next contact"
                            on_click=next
                            class=next_class
                        >
                            <ChevronRightIcon />
                        </Button>
                    </div>
                </Show>
            </div>
            <span id=hint_id class="sr-only">
                "Left and Right arrows turn the stack"
            </span>
            <LiveRegion message=announcement />
        </div>
    }
    .into_any()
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
pub fn Card01() -> impl IntoView {
    let saved_ids = RwSignal::new(Vec::<String>::new());
    let stack = ContactStackHandle::default();
    let (pressed, press) = use_press::<ContactStackPress>();
    let change_saved = Callback::new(move |(contact_id, is_saved): (String, bool)| {
        saved_ids.update(|current| with_saved(current, &contact_id, is_saved));
    });
    let steps = vec![
        AutoplayStep::new(1500.0, move || press.run(ContactStackPress::Save)),
        AutoplayStep::new(PRESS_LEAD, move || stack.toggle_saved()),
        AutoplayStep::new(1200.0, move || press.run(ContactStackPress::Next)),
        AutoplayStep::new(PRESS_LEAD, move || stack.next()),
    ];
    let options = AutoplayOptions::new().loop_after(700.0);
    let demo = use_card_demo(steps, options);
    view! {
        <div node_ref=demo.node_ref class="min-h-[12.75rem] w-full max-w-[21rem]">
            <ContactStack
                contacts=contacts()
                saved_ids=saved_ids
                on_saved_change=change_saved
                handle=stack
                pressed=pressed
                is_silent=demo.is_autoplaying
            />
        </div>
    }
}
