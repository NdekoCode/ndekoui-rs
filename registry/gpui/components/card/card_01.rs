use gpui::{ClickEvent, KeyDownEvent, Role};
use ndekoui_gpui::control::{prevent_default, stop_propagation};
use ndekoui_gpui::drawing::Roots;
use ndekoui_gpui::html;
use ndekoui_gpui::icons::{BookmarkIcon, CheckIcon, ChevronLeftIcon, ChevronRightIcon};
use ndekoui_gpui::prelude::*;

use crate::components::hooks::use_autoplay::{AutoplayOptions, AutoplayStep};
use crate::components::lib::demonstration::{
    PRESS_LEAD_MS, pressed_quiet_of, spoken_unless, use_press,
};
use crate::components::lib::recipes::focus_ring;
use crate::components::ui::avatar::Avatar;
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::components::ui::chat_motion::Swap;
use crate::components::ui::company_mark::{CompanyMark, CompanyMarkSize};
use crate::components::ui::live_region::LiveRegion;

use super::parts::deck::{Deck, depth_of, use_deck};
use super::parts::keys::{hold_focus_outside_cards, side_step_of};
use super::parts::people::{AMARA, INGRID, JONAS, MEI, Person, RAFAEL};
use super::parts::use_card_demo::use_card_demo;

const LAST_LAYER: usize = 2;

const PEEK_PX: i32 = 10;

const SCALE_STEP: f64 = 0.05;

const DROP_PX: i32 = 44;

const DROP_TILT_DEG: i32 = 3;

const LEAVE_MS: u64 = 240;

const PRESS_LEAD: f64 = PRESS_LEAD_MS as f64;

fn card_look() -> Look {
    Look::new()
        .bg(theme().card)
        .ring(theme().hairline, theme().border)
        .absolute()
        .left_0()
        .right_0()
        .bottom_0()
        .flex()
        .h(rems(9.0))
        .origin(0.5, 0.0)
        .flex_col()
        .justify_between()
        .rounded(theme().radius_xl)
        .p_4()
        .shadow_css(&[BoxShadow::new(px(0.0), px(1.0), black().opacity(0.04)).blur_radius(px(2.0))])
        .transition_curve(Curve::OutStrong)
}

fn front_look() -> Look {
    Look::new()
        .cursor_pointer()
        .hover(|look| look.ring_color(theme().foreground.opacity(0.25)))
}

fn travelling_look() -> Look {
    Look::new().transition(Moves::MOVE | Moves::OPACITY, 300, Curve::Default)
}

fn placed_look() -> Look {
    Look::new().no_transition()
}

fn stack_look() -> Look {
    Look::new()
        .flex()
        .w_full()
        .flex_col()
        .gap_3()
        .rounded(theme().radius_xl)
}

fn empty_look() -> Look {
    Look::new()
        .hairline_border()
        .border_color(theme().foreground.opacity(0.2))
        .text_color(theme().muted_foreground)
        .flex()
        .h(rems(9.0))
        .w_full()
        .items_center()
        .justify_center()
        .rounded(theme().radius_xl)
        .border_dashed()
        .text_size(px(13.0))
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ContactStackPress {
    Save,
    Next,
}

#[derive(Clone)]
struct StackActions {
    deck: Deck,
    toggle_saved: Callback<()>,
}

#[derive(Clone, Copy, PartialEq)]
pub struct ContactStackHandle {
    actions: CopyValue<Option<StackActions>>,
}

impl ContactStackHandle {
    pub fn next(&self) {
        let Some(actions) = self.actions.cloned() else {
            return;
        };
        actions.deck.next();
    }

    pub fn toggle_saved(&self) {
        let Some(actions) = self.actions.cloned() else {
            return;
        };
        actions.toggle_saved.call(());
    }
}

#[track_caller]
fn use_contact_stack_handle(window: &mut Window, cx: &mut App) -> ContactStackHandle {
    let actions = use_hook(window, cx, || CopyValue::new(None));
    ContactStackHandle { actions }
}

fn pose_of(offset_y: i32, scale: f64, tilt: i32) -> Look {
    Look::new()
        .translate_y(px(offset_y as f32))
        .scale(scale as f32)
        .rotate(tilt as f32)
}

fn opacity_of(is_shown: bool) -> f32 {
    if is_shown {
        return 1.0;
    }
    0.0
}

fn placement_of(depth: usize, is_out: bool, count: usize) -> Look {
    if is_out {
        let above_all = count + 1;
        return pose_of(DROP_PX, 1.0, DROP_TILT_DEG)
            .opacity(0.0)
            .z(above_all as i32);
    }
    let layer = depth.min(LAST_LAYER);
    let layer_number = layer as i32;
    let lift = layer_number * -PEEK_PX;
    let layer_share = layer as f64;
    let shrink = layer_share * SCALE_STEP;
    let scale = 1.0 - shrink;
    let is_shown = depth <= LAST_LAYER;
    let stack_order = count - depth;
    pose_of(lift, scale, 0)
        .opacity(opacity_of(is_shown))
        .z(stack_order as i32)
}

fn travel_of(is_placed: bool) -> Look {
    if is_placed {
        return placed_look();
    }
    travelling_look()
}

fn front_of(answers_press: bool) -> Look {
    if answers_press {
        return front_look();
    }
    Look::new()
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

#[derive(Clone)]
struct CardPlace {
    contact: Person,
    placement: Look,
    is_front: bool,
    is_placed: bool,
    is_saved: bool,
    is_save_pressed: bool,
}

struct ContactCard {
    key: Key,
    contact: Person,
    placement: Look,
    is_front: bool,
    is_placed: bool,
    can_turn: bool,
    is_saved: bool,
    is_save_pressed: bool,
    on_saved_change: EventHandler<(String, bool)>,
    on_turn: EventHandler<()>,
}

component!(ContactCard);

impl ContactCard {
    #[track_caller]
    pub fn new(contact: Person) -> Self {
        Self {
            key: Key::here(),
            contact,
            placement: Look::new(),
            is_front: false,
            is_placed: false,
            can_turn: false,
            is_saved: false,
            is_save_pressed: false,
            on_saved_change: Callback::new(|_| {}),
            on_turn: Callback::new(|_| {}),
        }
    }

    pub fn placement(mut self, placement: Look) -> Self {
        self.placement = placement;
        self
    }

    pub fn is_front(mut self, is_front: bool) -> Self {
        self.is_front = is_front;
        self
    }

    pub fn is_placed(mut self, is_placed: bool) -> Self {
        self.is_placed = is_placed;
        self
    }

    pub fn can_turn(mut self, can_turn: bool) -> Self {
        self.can_turn = can_turn;
        self
    }

    pub fn is_saved(mut self, is_saved: bool) -> Self {
        self.is_saved = is_saved;
        self
    }

    pub fn is_save_pressed(mut self, is_save_pressed: bool) -> Self {
        self.is_save_pressed = is_save_pressed;
        self
    }

    pub fn on_saved_change(mut self, on_saved_change: impl Fn((String, bool)) + 'static) -> Self {
        self.on_saved_change = Callback::new(on_saved_change);
        self
    }

    pub fn on_turn(mut self, on_turn: impl Fn(()) + 'static) -> Self {
        self.on_turn = Callback::new(on_turn);
        self
    }
}

impl RenderOnce for ContactCard {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self {
            contact,
            placement,
            is_front,
            is_placed,
            can_turn,
            is_saved,
            is_save_pressed,
            on_saved_change,
            on_turn,
            ..
        } = self;

        let save_label = save_label_of(is_saved);
        let answers_press = is_front && can_turn;
        let travel = travel_of(is_placed);
        let front = front_of(answers_press);
        let looks = cn([card_look(), travel, front]);
        let is_behind = !is_front;
        let pressed = pressed_quiet_of(is_save_pressed);
        let save_look = cn([Look::new().w(rems(4.75)), pressed]);
        let toggle = {
            let contact = contact.clone();
            let is_saved = is_saved.clone();
            move |_: ClickEvent| {
                stop_propagation();
                let contact_id = contact.id.to_string();
                on_saved_change.call((contact_id, !is_saved));
            }
        };
        html::tag()
            .look(cn([placement, looks]))
            .inert(is_behind)
            .data("aria-hidden", is_behind)
            .on_click(move |_| on_turn.call(()))
            .child(
                div()
                    .look(Look::new().flex().items_center().gap_3())
                    .child(Avatar::new().look(Look::new().size_10()).seed(contact.name))
                    .child(
                        div()
                            .look(Look::new().min_w_0())
                            .child(
                                div()
                                    .look(
                                        Look::new()
                                            .truncate()
                                            .text_sm()
                                            .line_height(rems(1.25))
                                            .font_weight(FontWeight::MEDIUM),
                                    )
                                    .child(contact.name),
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
                                    .child(contact.role),
                            ),
                    ),
            )
            .child(
                div()
                    .look(Look::new().flex().items_center().justify_between().gap_3())
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .flex()
                                    .min_w_0()
                                    .items_center()
                                    .gap_1p5()
                                    .text_xs()
                                    .line_height(rems(1.0)),
                            )
                            .child(
                                CompanyMark::new()
                                    .seed(contact.company)
                                    .size(CompanyMarkSize::Sm),
                            )
                            .child(div().look(Look::new().truncate()).child(contact.company)),
                    )
                    .child(
                        Button::new()
                            .look(save_look)
                            .r#type("button")
                            .size(ButtonSize::Sm)
                            .variant(ButtonVariant::Outline)
                            .aria_pressed(is_saved)
                            .on_click(toggle)
                            .child(Swap::new().swap_key(save_label).content(move || {
                                Roots::new()
                                    .when(is_saved, |parent| {
                                        parent.child(CheckIcon::new().look(Look::new().size_3p5()))
                                    })
                                    .when(!is_saved, |parent| {
                                        parent
                                            .child(BookmarkIcon::new().look(Look::new().size_3p5()))
                                    })
                            }))
                            .child(save_label),
                    ),
            )
    }
}

struct ContactStack {
    key: Key,
    contacts: Vec<Person>,
    saved_ids: Vec<String>,
    on_saved_change: EventHandler<(String, bool)>,
    handle: Option<ContactStackHandle>,
    pressed: Option<ContactStackPress>,
    is_silent: bool,
}

component!(ContactStack);

impl ContactStack {
    #[track_caller]
    pub fn new(contacts: Vec<Person>, saved_ids: Vec<String>) -> Self {
        Self {
            key: Key::here(),
            contacts,
            saved_ids,
            on_saved_change: Callback::new(|_| {}),
            handle: None,
            pressed: None,
            is_silent: false,
        }
    }

    pub fn on_saved_change(mut self, on_saved_change: impl Fn((String, bool)) + 'static) -> Self {
        self.on_saved_change = Callback::new(on_saved_change);
        self
    }

    pub fn handle(mut self, handle: ContactStackHandle) -> Self {
        self.handle = Some(handle);
        self
    }

    pub fn pressed(mut self, pressed: ContactStackPress) -> Self {
        self.pressed = Some(pressed);
        self
    }

    pub fn is_silent(mut self, is_silent: bool) -> Self {
        self.is_silent = is_silent;
        self
    }
}

impl RenderOnce for ContactStack {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            contacts,
            saved_ids,
            on_saved_change,
            handle,
            pressed,
            is_silent,
            ..
        } = self;

        let group_id = use_id(window, cx);
        let cards_id = format!("{group_id}-cards");
        let count = contacts.len();
        let deck = use_deck(window, cx, count, LEAVE_MS);
        let can_turn = count > 1;
        let front = deck.front();
        let front_contact = contacts.get(front).copied();
        let saved_now = saved_ids.clone();
        let toggle_front_saved = use_callback(window, cx, {
            let front_contact = front_contact.clone();
            let on_saved_change = on_saved_change.clone();
            move |_: ()| {
                let Some(contact) = front_contact else {
                    return;
                };
                let is_saved = is_saved_in(&saved_now, contact.id);
                let contact_id = contact.id.to_string();
                on_saved_change.call((contact_id, !is_saved));
            }
        });
        if let Some(handle) = handle {
            let kept = handle.actions;
            let actions = StackActions {
                deck,
                toggle_saved: toggle_front_saved,
            };
            kept.set(Some(actions));
        }
        let Some(shown) = front_contact else {
            return div()
                .look(empty_look())
                .child("No contacts yet")
                .into_any_element();
        };
        let turn_with_keys = {
            let cards_id = cards_id.clone();
            let group_id = group_id.clone();
            move |event: KeyDownEvent| {
                let key = html::key_of(&event);
                let step = side_step_of(&key);
                if step == 0 {
                    return;
                }
                prevent_default();
                hold_focus_outside_cards(&cards_id, &group_id);
                if step == 1 {
                    deck.next();
                    return;
                }
                deck.previous();
            }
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
        let next_look = cn([
            Look::new().text_color(theme().muted_foreground),
            next_pressed,
        ]);
        let group_look = cn([stack_look(), focus_ring()]);
        html::tag()
            .id(group_id)
            .look(group_look)
            .role(Role::Group)
            .aria_label("Contacts")
            .title("Left and Right arrows turn the stack")
            .tabindex(0)
            .on_key_down(turn_with_keys)
            .child(
                html::tag()
                    .id(cards_id)
                    .tabindex(-1)
                    .look(Look::new().relative().h(rems(10.25)))
                    .role(Role::List)
                    .children(places.into_iter().map(|place| {
                        ContactCard::new(place.contact)
                            .key(place.contact.id)
                            .placement(place.placement.clone())
                            .is_front(place.is_front)
                            .is_placed(place.is_placed)
                            .can_turn(can_turn)
                            .is_saved(place.is_saved)
                            .is_save_pressed(place.is_save_pressed)
                            .on_saved_change({
                                let on_saved_change = on_saved_change.clone();
                                move |event| on_saved_change.call(event)
                            })
                            .on_turn({
                                let deck = deck.clone();
                                move |_| deck.next()
                            })
                    })),
            )
            .child(
                div()
                    .look(
                        Look::new()
                            .flex()
                            .h_7()
                            .items_center()
                            .justify_between()
                            .gap_2()
                            .pl_1(),
                    )
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .text_color(theme().muted_foreground)
                                    .text_xs()
                                    .line_height(rems(1.0))
                                    .tabular(),
                            )
                            .child(format!("{position} of {count}")),
                    )
                    .when(can_turn, |parent| {
                        parent.child(
                            div()
                                .look(Look::new().flex().items_center().gap_1())
                                .child(
                                    Button::new()
                                        .look(Look::new().text_color(theme().muted_foreground))
                                        .r#type("button")
                                        .variant(ButtonVariant::Ghost)
                                        .size(ButtonSize::IconSm)
                                        .aria_label("Previous contact")
                                        .on_click({
                                            let deck = deck.clone();
                                            move |_| deck.previous()
                                        })
                                        .child(ChevronLeftIcon::new()),
                                )
                                .child(
                                    Button::new()
                                        .look(next_look)
                                        .r#type("button")
                                        .variant(ButtonVariant::Ghost)
                                        .size(ButtonSize::IconSm)
                                        .aria_label("Next contact")
                                        .on_click(move |_| deck.next())
                                        .child(ChevronRightIcon::new()),
                                ),
                        )
                    }),
            )
            .child(LiveRegion::new().message(message))
            .into_any_element()
    }
}

fn contacts() -> Vec<Person> {
    vec![AMARA, JONAS, MEI, RAFAEL, INGRID]
}

fn with_saved(saved_ids: &mut Vec<String>, contact_id: &str, is_saved: bool) {
    saved_ids.retain(|saved_id| saved_id != contact_id);
    if is_saved {
        saved_ids.push(contact_id.to_string());
    }
}

pub struct Card01 {
    key: Key,
}

component!(Card01);
ndekoui_gpui::default_new!(Card01);

#[allow(dead_code)]
impl Card01 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for Card01 {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let saved_ids = use_signal(window, cx, Vec::<String>::new);
        let stack = use_contact_stack_handle(window, cx);
        let (pressed, press) = use_press::<ContactStackPress>(window, cx);
        let demo = use_card_demo(
            window,
            cx,
            vec![
                AutoplayStep::new(1500.0, {
                    let press = press.clone();
                    move || press.call(ContactStackPress::Save)
                }),
                AutoplayStep::new(PRESS_LEAD, {
                    let stack = stack.clone();
                    move || stack.toggle_saved()
                }),
                AutoplayStep::new(1200.0, move || press.call(ContactStackPress::Next)),
                AutoplayStep::new(PRESS_LEAD, {
                    let stack = stack.clone();
                    move || stack.next()
                }),
            ],
            AutoplayOptions::new().loop_after(700.0),
        );
        let change_saved = {
            let saved_ids = saved_ids.clone();
            move |(contact_id, is_saved): (String, bool)| {
                saved_ids.with_mut(|current| with_saved(current, &contact_id, is_saved));
            }
        };
        div()
            .look(cn([
                Look::new().min_h(rems(12.75)).w_full().max_w(rems(21.0)),
                Look::new().min_h(demo.kept.min_height()),
            ]))
            .child(
                ContactStack::new(contacts(), saved_ids())
                    .on_saved_change(change_saved)
                    .handle(stack)
                    .when_some(pressed(), |parent, pressed| parent.pressed(pressed))
                    .is_silent(demo.is_autoplaying()),
            )
            .child(demo.autoplay.probe())
            .child(demo.kept.probe())
    }
}
