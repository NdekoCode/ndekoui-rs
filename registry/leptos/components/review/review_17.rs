use js_sys::{Array, Function, Object, Reflect};
use leptos::ev;
use leptos::html::{Div, Span};
use leptos::prelude::*;
use leptos::wasm_bindgen::{JsCast, JsValue};
use leptos::web_sys::Element;
use ndekoui_leptos::icons::{LockIcon, RotateCcwIcon, XIcon};
use ndekoui_leptos::motion::{PresenceRow, use_row_presence, use_swap};
use ndekoui_leptos::{cn, use_id, use_prefers_reduced_motion};

use crate::components::hooks::use_autoplay::{AutoplayOptions, AutoplayStep, use_autoplay};
use crate::components::hooks::use_kept_height::use_kept_height;
use crate::components::hooks::use_timeouts::use_timeouts;
use crate::components::lib::agent_run::{RiskLevel, SeriesSlot, series_color_of};
use crate::components::lib::demonstration::{
    PRESS_LEAD_MS, hold, pressed_solid_of, spoken_unless, use_press,
};
use crate::components::lib::motion_presets::fade_presence;
use crate::components::lib::words::count_of;
use crate::components::ui::animated_size::AnimatedSize;
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::components::ui::chat_motion::Fold;
use crate::components::ui::company_mark::CompanyMark;
use crate::components::ui::drawn_check::{DrawnCheck, DrawnCheckEntrance, DrawnCheckTone};
use crate::components::ui::live_region::LiveRegion;
use crate::components::ui::mesh_tile::MeshTile;
use crate::components::ui::morph_button::{MorphButton, MorphLabels, MorphState};
use crate::components::ui::switch::Switch;

use super::parts::risk_badge::RiskBadge;
use super::parts::settled_line::SettledLine;
use super::parts::use_container_width::use_container_width;
use super::parts::use_focus_hand_off::use_focus_hand_off;

/// One permission an app asks for.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct AppScope {
    pub id: &'static str,
    pub title: &'static str,
    pub description: &'static str,
    pub risk: RiskLevel,
    /// A person can switch it off. A scope that is not optional is always
    /// asked for.
    pub is_optional: bool,
    /// What stops working while it is off.
    pub without: Option<&'static str>,
}

/// Where the connection stands.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ConnectPhase {
    Asking,
    Connecting,
    Connected,
    Declined,
}

/// The control a demonstration holds down: Connect, Disconnect or a scope
/// by its id.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ConnectAppPress {
    Connect,
    Disconnect,
    Scope(&'static str),
}

/// The agent that asks to connect.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ConnectAgent {
    pub name: &'static str,
    pub series: SeriesSlot,
}

#[derive(Clone, Copy)]
struct ConnectActions {
    toggle_scope: Callback<&'static str>,
    connect: Callback<()>,
    disconnect: Callback<()>,
}

/// Switches scopes and connects from outside, for a demonstration or a
/// shortcut of the page.
#[derive(Clone, Copy)]
pub struct ConnectAppHandle {
    actions: StoredValue<Option<ConnectActions>>,
}

impl Default for ConnectAppHandle {
    fn default() -> Self {
        Self {
            actions: StoredValue::new(None),
        }
    }
}

impl ConnectAppHandle {
    pub fn toggle_scope(&self, scope_id: &'static str) {
        let Some(actions) = self.actions.get_value() else {
            return;
        };
        actions.toggle_scope.run(scope_id);
    }

    pub fn connect(&self) {
        let Some(actions) = self.actions.get_value() else {
            return;
        };
        actions.connect.run(());
    }

    pub fn disconnect(&self) {
        let Some(actions) = self.actions.get_value() else {
            return;
        };
        actions.disconnect.run(());
    }
}

const HANDSHAKE_MS: u64 = 1500;

const DOT_PX: f64 = 8.0;

const TILE: &str = "size-12 rounded-xl";

/// Motion eases each keyframe of a tween in and out.
const KEYFRAME_EASING: &str = "ease-in-out";

fn connect_labels_of(count: usize) -> MorphLabels {
    let permissions = count_of(count, "permission", None);
    let idle = format!("Connect with {permissions}");
    MorphLabels::new(idle, "Connecting", "Connected")
}

fn connect_state_of(phase: ConnectPhase) -> MorphState {
    if phase == ConnectPhase::Connecting {
        return MorphState::Busy;
    }
    MorphState::Idle
}

/// What the card shows below the handshake.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum ConnectView {
    Asking,
    Connected,
    Declined,
}

fn view_of(phase: ConnectPhase) -> ConnectView {
    match phase {
        ConnectPhase::Connected => ConnectView::Connected,
        ConnectPhase::Declined => ConnectView::Declined,
        _ => ConnectView::Asking,
    }
}

fn view_key_of(view: &ConnectView) -> &'static str {
    match view {
        ConnectView::Asking => "asking",
        ConnectView::Connected => "connected",
        ConnectView::Declined => "declined",
    }
}

fn is_linked_phase(phase: ConnectPhase) -> bool {
    let is_connecting = phase == ConnectPhase::Connecting;
    let is_connected = phase == ConnectPhase::Connected;
    is_connecting || is_connected
}

fn toggled(ids: &mut Vec<&'static str>, id: &'static str) {
    let has_id = ids.contains(&id);
    if has_id {
        ids.retain(|entry| *entry != id);
        return;
    }
    ids.push(id);
}

fn line_scale_of(is_linked: bool) -> &'static str {
    if is_linked {
        return "scale-x-100";
    }
    "scale-x-0"
}

fn dashed_tone_of(is_linked: bool) -> &'static str {
    if is_linked {
        return "opacity-0";
    }
    "opacity-100"
}

fn translate_of(x: f64) -> String {
    let is_home = x == 0.0;
    if is_home {
        return "none".to_string();
    }
    format!("translateX({x}px)")
}

/// The dot's look at rest, as motion writes it: hidden, at the start of
/// the line or at its end once linked.
fn dot_style_of(phase: ConnectPhase, travel: f64) -> String {
    let is_linked = is_linked_phase(phase);
    let x = travel_of_linked(is_linked, travel);
    let transform = translate_of(x);
    format!("opacity:0;transform:{transform}")
}

fn travel_of_linked(is_linked: bool, travel: f64) -> f64 {
    if is_linked {
        return travel;
    }
    0.0
}

fn row_pressed_of(is_pressed: bool) -> &'static str {
    if is_pressed {
        return "scale-[0.985] bg-foreground/[0.06]";
    }
    ""
}

fn off_tone_of(is_on: bool) -> &'static str {
    if is_on {
        return "";
    }
    "opacity-60"
}

/// One keyframe of a Web Animation, eased in and out up to the next one.
fn keyframe(property: &str, value: &str, offset: Option<f64>) -> Object {
    let frame = Object::new();
    let _ = Reflect::set(&frame, &property.into(), &value.into());
    let _ = Reflect::set(&frame, &"easing".into(), &KEYFRAME_EASING.into());
    if let Some(at) = offset {
        let _ = Reflect::set(&frame, &"offset".into(), &JsValue::from_f64(at));
    }
    frame
}

/// Plays keyframes once with the Web Animations API, when the engine has
/// it. The first keyframe holds through the delay; the inline style shows
/// again once it ends.
fn play_once(element: &Element, frames: Vec<Object>, duration: f64, delay: f64) {
    let options = Object::new();
    let _ = Reflect::set(&options, &"duration".into(), &JsValue::from_f64(duration));
    let _ = Reflect::set(&options, &"delay".into(), &JsValue::from_f64(delay));
    let _ = Reflect::set(&options, &"fill".into(), &"backwards".into());
    let Ok(method) = Reflect::get(element, &"animate".into()) else {
        return;
    };
    let Ok(animate) = method.dyn_into::<Function>() else {
        return;
    };
    let keyframes: Array = frames.into_iter().collect();
    let _ = animate.call2(element, &keyframes, &options);
}

/// The dot runs the line while the agent and the app connect, as motion's
/// `x: [0, travel]` and `opacity: [0, 1, 1, 0]` over 800ms after 200ms.
fn play_dot(element: &Element, travel: f64) {
    let end = format!("translateX({travel}px)");
    let path = vec![
        keyframe("transform", "translateX(0px)", None),
        keyframe("transform", &end, None),
    ];
    play_once(element, path, 800.0, 200.0);
    let fade = vec![
        keyframe("opacity", "0", Some(0.0)),
        keyframe("opacity", "1", Some(0.12)),
        keyframe("opacity", "1", Some(0.85)),
        keyframe("opacity", "0", Some(1.0)),
    ];
    play_once(element, fade, 800.0, 200.0);
}

/// A tile swells once as the dot reaches it, as motion's
/// `scale: [1, 1.06, 1]` over 400ms after a second.
fn play_settle(element: &Element) {
    let frames = vec![
        keyframe("transform", "scale(1)", None),
        keyframe("transform", "scale(1.06)", None),
        keyframe("transform", "scale(1)", None),
    ];
    play_once(element, frames, 400.0, 1000.0);
}

/// One side of the handshake: a tile that swells as the link lands, and
/// its name.
#[component]
fn TileSide(name: &'static str, phase: Signal<ConnectPhase>, children: Children) -> impl IntoView {
    let should_reduce_motion = use_prefers_reduced_motion();
    let tile = NodeRef::<Span>::new();
    Effect::watch(
        move || phase.get(),
        move |current, _, _| {
            let is_connecting = *current == ConnectPhase::Connecting;
            if !is_connecting {
                return;
            }
            if should_reduce_motion.get_untracked() {
                return;
            }
            let Some(element) = tile.get_untracked() else {
                return;
            };
            play_settle(&element);
        },
        false,
    );
    view! {
        <span class="flex w-20 flex-col items-center gap-1.5 @sm:w-28">
            <span node_ref=tile class="inline-flex">
                {children()}
            </span>
            <span class="text-muted-foreground max-w-full truncate text-xs">{name}</span>
        </span>
    }
}

/// The agent's tile and the app's, with the line between them that a dot
/// runs once they connect.
#[component]
fn Handshake(
    agent: ConnectAgent,
    app_name: &'static str,
    phase: Signal<ConnectPhase>,
) -> impl IntoView {
    let should_reduce_motion = use_prefers_reduced_motion();
    let line = NodeRef::<Span>::new();
    let dot = NodeRef::<Span>::new();
    let width = use_container_width(line, 96.0);
    let travel = Signal::derive(move || {
        let room = width.get() - DOT_PX;
        room.max(0.0)
    });
    let is_linked = Signal::derive(move || is_linked_phase(phase.get()));
    Effect::watch(
        move || phase.get(),
        move |current, _, _| {
            let is_connecting = *current == ConnectPhase::Connecting;
            if !is_connecting {
                return;
            }
            if should_reduce_motion.get_untracked() {
                return;
            }
            let Some(element) = dot.get_untracked() else {
                return;
            };
            play_dot(&element, travel.get_untracked());
        },
        false,
    );
    let dashed_class = move || {
        let tone = dashed_tone_of(is_linked.get());
        cn(&[
            "border-foreground/25 absolute inset-x-0 top-0 border-t border-dashed transition-opacity duration-300",
            tone,
        ])
    };
    let solid_class = move || {
        let scale = line_scale_of(is_linked.get());
        cn(&[
            "bg-primary absolute inset-x-0 top-0 h-px origin-left transition-[scale] duration-500 ease-(--ease-out-strong)",
            scale,
        ])
    };
    let dot_style = move || dot_style_of(phase.get(), travel.get());
    let agent_color = series_color_of(agent.series);
    view! {
        <div aria-hidden="true" class="flex items-start justify-center">
            <TileSide name=agent.name phase=phase>
                <MeshTile seed=agent.name color=agent_color class=TILE />
            </TileSide>
            <span node_ref=line class="relative mt-6 h-px max-w-40 min-w-12 flex-1">
                <span class=dashed_class></span>
                <span class=solid_class></span>
                <span
                    node_ref=dot
                    style=dot_style
                    class="bg-primary absolute start-0 top-1/2 size-2 -translate-y-1/2 rounded-full"
                ></span>
            </span>
            <TileSide name=app_name phase=phase>
                <CompanyMark seed=app_name class=TILE />
            </TileSide>
        </div>
    }
}

/// The switch of an optional scope, or a lock on a required one.
fn control_of(
    scope: AppScope,
    is_on: Signal<bool>,
    is_locked: Signal<bool>,
    on_toggle: Callback<&'static str>,
) -> AnyView {
    if !scope.is_optional {
        return view! {
            <LockIcon class="text-muted-foreground size-3.5" />
            <span class="sr-only">"Required"</span>
        }
        .into_any();
    }
    let label = format!("Allow {}", scope.title);
    let toggle = Callback::new(move |_: bool| on_toggle.run(scope.id));
    view! {
        <Switch checked=is_on disabled=is_locked on_checked_change=toggle attr:aria-label=label />
    }
    .into_any()
}

/// One scope: its switch or lock, its title, what it allows, its risk, and
/// what stops working while it is off.
#[component]
fn ScopeRow(
    scope: AppScope,
    is_on: Signal<bool>,
    is_locked: Signal<bool>,
    is_pressed: Signal<bool>,
    on_toggle: Callback<&'static str>,
) -> impl IntoView {
    let shows_without = Signal::derive(move || {
        let has_without = scope.without.is_some();
        has_without && !is_on.get()
    });
    let row_class = move || {
        let pressed = row_pressed_of(is_pressed.get());
        cn(&[
            "flex flex-col rounded-md px-2 py-2 transition-[background-color,scale] duration-150 ease-(--ease-out-strong)",
            pressed,
        ])
    };
    let text_class = move || {
        let tone = off_tone_of(is_on.get());
        cn(&[
            "flex min-w-0 flex-1 flex-col gap-0.5 transition-opacity duration-150",
            tone,
        ])
    };
    let control = control_of(scope, is_on, is_locked, on_toggle);
    view! {
        <li class=row_class>
            <div class="flex items-start gap-3">
                <span class="mt-0.5 flex h-5 w-8 shrink-0 items-center justify-center">{control}</span>
                <span class=text_class>
                    <span class="text-[13px] font-medium">{scope.title}</span>
                    <span class="text-muted-foreground text-xs leading-5">{scope.description}</span>
                    <RiskBadge risk=scope.risk class="mt-1 @sm:hidden" />
                </span>
                <RiskBadge risk=scope.risk class="mt-0.5 hidden @sm:inline-flex" />
            </div>
            <Fold open=shows_without>
                <p class="text-muted-foreground ps-11 pt-1 text-xs leading-5">
                    "Without it: " {scope.without}
                </p>
            </Fold>
        </li>
    }
}

/// One face of the card, fading in or out as the other takes its place.
#[component]
fn FaceRow(presence: PresenceRow, children: Children) -> impl IntoView {
    let presence = use_row_presence(presence, fade_presence());
    view! {
        <div style=move || presence.style() node_ref=presence.node()>
            {children()}
        </div>
    }
}

fn first_ids_of(
    defaults: Option<&Vec<&'static str>>,
    all_ids: &[&'static str],
) -> Vec<&'static str> {
    let Some(given) = defaults else {
        return all_ids.to_vec();
    };
    given.clone()
}

/// An agent asking to connect to an app: the handshake, each scope with
/// its risk and a switch for the optional ones, and Connect, which turns
/// the card into the connection with a way back.
#[component]
fn ConnectApp(
    agent: ConnectAgent,
    app_name: &'static str,
    scopes: Vec<AppScope>,
    /// The scopes switched on when the card first shows. All of them when
    /// left out.
    default_granted_ids: Option<Vec<&'static str>>,
    default_phase: ConnectPhase,
    /// Putting the card back to its first state: change this number.
    reset_token: Signal<u32>,
    handle: ConnectAppHandle,
    pressed: Signal<Option<ConnectAppPress>>,
    /// A demonstration is not read aloud.
    is_demonstrating: Signal<bool>,
) -> impl IntoView {
    let all_ids: Vec<&'static str> = scopes.iter().map(|scope| scope.id).collect();
    let first_ids = first_ids_of(default_granted_ids.as_ref(), &all_ids);
    let first_ids = StoredValue::new(first_ids);
    let granted_ids = RwSignal::new(first_ids.get_value());
    let phase = RwSignal::new(default_phase);
    let notice = RwSignal::new(String::new());
    let title_id = StoredValue::new(use_id());
    let timeouts = use_timeouts();
    let view = Memo::new(move |_| view_of(phase.get()));
    let view_key = Signal::derive(move || view_key_of(&view.get()).to_string());
    let hand_off = use_focus_hand_off(view_key);
    let required_ids: Vec<&'static str> = scopes
        .iter()
        .filter(|scope| !scope.is_optional)
        .map(|scope| scope.id)
        .collect();
    let scopes = StoredValue::new(scopes);
    let active_ids = Memo::new(move |_| {
        let granted = granted_ids.get();
        all_ids
            .iter()
            .copied()
            .filter(|id| {
                let is_required = required_ids.contains(id);
                let is_granted = granted.contains(id);
                is_required || is_granted
            })
            .collect::<Vec<_>>()
    });
    let is_locked = Signal::derive(move || phase.get() == ConnectPhase::Connecting);
    let labels = Signal::derive(move || connect_labels_of(active_ids.with(Vec::len)));
    Effect::watch(
        move || reset_token.get(),
        move |_, _, _| {
            timeouts.clear_all();
            granted_ids.set(first_ids.get_value());
            phase.set(default_phase);
        },
        false,
    );
    let toggle_scope = Callback::new(move |scope_id: &'static str| {
        let found = scopes.with_value(|all| all.iter().find(|scope| scope.id == scope_id).copied());
        let is_optional = found.is_some_and(|scope| scope.is_optional);
        let can_toggle = is_optional && !is_locked.get_untracked();
        if !can_toggle {
            return;
        }
        granted_ids.update(|current| toggled(current, scope_id));
    });
    let connect = Callback::new(move |()| {
        let is_asking = phase.get_untracked() == ConnectPhase::Asking;
        if !is_asking {
            return;
        }
        let granted = active_ids.get_untracked().len();
        phase.set(ConnectPhase::Connecting);
        notice.set(format!("Connecting to {app_name}"));
        let land = move || {
            hand_off.mark_if_focus_inside();
            phase.set(ConnectPhase::Connected);
            let scopes_word = count_of(granted, "scope", None);
            notice.set(format!("Connected to {app_name} with {scopes_word}"));
        };
        timeouts.schedule(land, HANDSHAKE_MS);
    });
    let disconnect = Callback::new(move |()| {
        hand_off.mark_if_focus_inside();
        phase.set(ConnectPhase::Asking);
        notice.set(format!("Disconnected from {app_name}"));
    });
    let decline = Callback::new(move |_: ev::MouseEvent| {
        hand_off.mark_if_focus_inside();
        phase.set(ConnectPhase::Declined);
        notice.set(format!("{app_name} was not connected"));
    });
    let reconsider = Callback::new(move |()| {
        hand_off.mark_if_focus_inside();
        phase.set(ConnectPhase::Asking);
    });
    handle.actions.set_value(Some(ConnectActions {
        toggle_scope,
        connect,
        disconnect,
    }));
    let faces = use_swap(view, view_key_of);
    let is_disconnect_pressed =
        Signal::derive(move || pressed.get() == Some(ConnectAppPress::Disconnect));
    let connect_class = Signal::derive(move || {
        let is_pressed = pressed.get() == Some(ConnectAppPress::Connect);
        pressed_solid_of(is_pressed).to_string()
    });
    let connect_state = Signal::derive(move || connect_state_of(phase.get()));
    let press_connect = Callback::new(move |_: ev::MouseEvent| connect.run(()));
    let phase_signal: Signal<ConnectPhase> = phase.into();
    let content_of = move |face: ConnectView| match face {
        ConnectView::Connected => {
            let scopes_word = move || count_of(active_ids.with(Vec::len), "scope", None);
            view! {
                <SettledLine
                    icon=|| view! { <DrawnCheck tone=DrawnCheckTone::Success entrance=DrawnCheckEntrance::Draw /> }
                    action_label="Disconnect"
                    action_icon=|| view! { <XIcon /> }
                    on_action=disconnect
                    is_action_pressed=is_disconnect_pressed
                    class="pt-3"
                >
                    <span class="font-medium">"Connected, " {scopes_word}</span>
                    <span class="text-muted-foreground">" for " {agent.name} " in " {app_name}</span>
                </SettledLine>
            }
            .into_any()
        }
        ConnectView::Declined => view! {
            <SettledLine
                icon=|| view! { <XIcon class="text-muted-foreground size-4" /> }
                action_label="Reconsider"
                action_icon=|| view! { <RotateCcwIcon /> }
                on_action=reconsider
                class="pt-3"
            >
                <span class="text-muted-foreground">
                    "Not connected, " {agent.name} " will not use " {app_name}
                </span>
            </SettledLine>
        }
        .into_any(),
        ConnectView::Asking => {
            let rows = scopes.with_value(|all| {
                all.iter()
                    .copied()
                    .map(|scope| {
                        let is_on =
                            Signal::derive(move || active_ids.with(|ids| ids.contains(&scope.id)));
                        let is_pressed = Signal::derive(move || {
                            pressed.get() == Some(ConnectAppPress::Scope(scope.id))
                        });
                        view! {
                            <ScopeRow
                                scope=scope
                                is_on=is_on
                                is_locked=is_locked
                                is_pressed=is_pressed
                                on_toggle=toggle_scope
                            />
                        }
                    })
                    .collect_view()
            });
            let labelled_by = title_id.get_value();
            let paragraph_id = title_id.get_value();
            view! {
                <div role="group" aria-labelledby=labelled_by class="flex flex-col gap-3 p-4">
                    <div class="flex flex-col gap-1 text-center">
                        <p id=paragraph_id class="text-sm font-medium text-balance">
                            {agent.name} " wants to connect to " {app_name}
                        </p>
                        <p class="text-muted-foreground text-xs">"Switch off what it should not do"</p>
                    </div>
                    <ul aria-label="Permissions asked" class="bg-foreground/[0.04] flex flex-col gap-0.5 rounded-lg p-1">
                        {rows}
                    </ul>
                    <div class="flex flex-wrap items-center gap-2">
                        <MorphButton
                            r#type="button"
                            size=ButtonSize::Sm
                            state=connect_state
                            labels=labels
                            on_click=press_connect
                            class=connect_class
                        />
                        <Button
                            r#type="button"
                            size=ButtonSize::Sm
                            variant=ButtonVariant::Outline
                            disabled=is_locked
                            on_click=decline
                        >
                            "Not now"
                        </Button>
                    </div>
                </div>
            }
            .into_any()
        }
    };
    let message = Signal::derive(move || {
        let current = notice.get();
        spoken_unless(is_demonstrating.get(), &current).to_string()
    });
    view! {
        <div node_ref=hand_off.root class="surface-raised @container overflow-hidden rounded-xl">
            <div class="px-4 pt-5">
                <Handshake agent=agent app_name=app_name phase=phase_signal />
            </div>
            <AnimatedSize>
                <For each=move || faces.rows() key=|row| row.key let:row>
                    <FaceRow presence=row.presence>{content_of(row.item)}</FaceRow>
                </For>
            </AnimatedSize>
            <LiveRegion message=message />
        </div>
    }
}

const REVIEWER: ConnectAgent = ConnectAgent {
    name: "Reviewer",
    series: SeriesSlot::Four,
};

const SCOPES: [AppScope; 4] = [
    AppScope {
        id: "invoices",
        title: "Read invoices",
        description: "See invoice lists, amounts and due dates",
        risk: RiskLevel::Low,
        is_optional: false,
        without: None,
    },
    AppScope {
        id: "contacts",
        title: "Read customer contacts",
        description: "See names, emails and phone numbers of customers",
        risk: RiskLevel::Medium,
        is_optional: true,
        without: Some("it cannot tell who an invoice belongs to"),
    },
    AppScope {
        id: "drafts",
        title: "Create draft invoices",
        description: "Write drafts that stay private until you send them",
        risk: RiskLevel::Medium,
        is_optional: true,
        without: Some("it can only read, so it cannot prepare a draft"),
    },
    AppScope {
        id: "send",
        title: "Send invoices to customers",
        description: "Email an invoice to a customer on your behalf",
        risk: RiskLevel::High,
        is_optional: true,
        without: Some("a draft waits for you to send it yourself"),
    },
];

const RESTING_IDS: [&str; 2] = ["contacts", "drafts"];

const PRESS_LEAD: f64 = PRESS_LEAD_MS as f64;

fn resting_ids_of(is_resting: bool) -> Option<Vec<&'static str>> {
    if is_resting {
        return Some(RESTING_IDS.to_vec());
    }
    None
}

fn resting_phase_of(is_resting: bool) -> ConnectPhase {
    if is_resting {
        return ConnectPhase::Connected;
    }
    ConnectPhase::Asking
}

/// The card and its demonstration: Send invoices is switched off, then
/// the agent connects with the rest.
#[component]
fn ConnectDemo(is_resting: bool) -> impl IntoView {
    let round = RwSignal::new(0_u32);
    let card = ConnectAppHandle::default();
    let (pressed, press) = use_press::<ConnectAppPress>();
    let reset_demo = move || round.update(|current| *current += 1);
    let steps = vec![
        AutoplayStep::new(1600.0, move || press.run(ConnectAppPress::Scope("send"))),
        AutoplayStep::new(PRESS_LEAD, move || card.toggle_scope("send")),
        AutoplayStep::new(1900.0, move || press.run(ConnectAppPress::Connect)),
        AutoplayStep::new(PRESS_LEAD, move || card.connect()),
        AutoplayStep::new(4200.0, hold),
    ];
    let options = AutoplayOptions::new()
        .loop_after(1800.0)
        .on_reset(reset_demo);
    let demo = use_autoplay::<Div>(steps, options);
    use_kept_height(demo.node_ref);
    view! {
        <div node_ref=demo.node_ref class="flex min-h-[31rem] w-full max-w-[30rem] flex-col">
            <ConnectApp
                agent=REVIEWER
                app_name="Kasai Ledger"
                scopes=SCOPES.to_vec()
                default_granted_ids=resting_ids_of(is_resting)
                default_phase=resting_phase_of(is_resting)
                reset_token=round.into()
                handle=card
                pressed=pressed
                is_demonstrating=demo.is_autoplaying
            />
        </div>
    }
}

/// An agent asking to connect to an app, with each permission's risk, a
/// switch for the optional ones, and a handshake once it connects. Under
/// reduced motion the card rests connected without sending invoices.
#[component]
pub fn Review17() -> impl IntoView {
    let should_reduce_motion = use_prefers_reduced_motion();
    move || {
        let is_resting = should_reduce_motion.get();
        view! { <ConnectDemo is_resting=is_resting /> }
    }
}
