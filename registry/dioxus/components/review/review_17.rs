use dioxus::prelude::*;
use ndekoui_dioxus::icons::{LockIcon, RotateCcwIcon, XIcon};
use ndekoui_dioxus::motion::{PresenceRow, use_row_presence, use_swap};
use ndekoui_dioxus::{cn, use_id, use_prefers_reduced_motion};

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
#[derive(Clone, Copy, PartialEq)]
pub struct ConnectAppHandle {
    actions: CopyValue<Option<ConnectActions>>,
}

impl ConnectAppHandle {
    pub fn toggle_scope(&self, scope_id: &'static str) {
        let Some(actions) = self.actions.cloned() else {
            return;
        };
        actions.toggle_scope.call(scope_id);
    }

    pub fn connect(&self) {
        let Some(actions) = self.actions.cloned() else {
            return;
        };
        actions.connect.call(());
    }

    pub fn disconnect(&self) {
        let Some(actions) = self.actions.cloned() else {
            return;
        };
        actions.disconnect.call(());
    }
}

/// A handle for a connect card, kept for the life of the component.
fn use_connect_app_handle() -> ConnectAppHandle {
    let actions = use_hook(|| CopyValue::new(None));
    ConnectAppHandle { actions }
}

const HANDSHAKE_MS: u64 = 1500;

const DOT_PX: f64 = 8.0;

const TILE: &str = "size-12 rounded-xl";

/// Where the script takes the handshake's mark and the dot's travel.
const MARK_SLOT: &str = "__MARK__";

const TRAVEL_SLOT: &str = "__TRAVEL__";

/// The dot runs the line, as motion's `x: [0, travel]` and
/// `opacity: [0, 1, 1, 0]` over 800ms after 200ms, and each tile swells
/// as it lands, as `scale: [1, 1.06, 1]` over 400ms after a second. Motion
/// eases each keyframe in and out.
const PLAY_HANDSHAKE: &str = r#"
const mark = "__MARK__";
const travel = __TRAVEL__;
const easing = "ease-in-out";
const dot = document.querySelector(`[data-ndekoui-dot="${mark}"]`);
const tiles = document.querySelectorAll(`[data-ndekoui-settle="${mark}"]`);
if (dot?.animate) {
  const path = [
    { transform: "translateX(0px)", easing },
    { transform: `translateX(${travel}px)`, easing },
  ];
  dot.animate(path, { duration: 800, delay: 200, fill: "backwards" });
  const fade = [
    { opacity: 0, offset: 0, easing },
    { opacity: 1, offset: 0.12, easing },
    { opacity: 1, offset: 0.85, easing },
    { opacity: 0, offset: 1, easing },
  ];
  dot.animate(fade, { duration: 800, delay: 200, fill: "backwards" });
}
const swell = [
  { transform: "scale(1)", easing },
  { transform: "scale(1.06)", easing },
  { transform: "scale(1)", easing },
];
for (const tile of tiles) {
  tile.animate?.(swell, { duration: 400, delay: 1000, fill: "backwards" });
}
"#;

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

fn travel_of_linked(is_linked: bool, travel: f64) -> f64 {
    if is_linked {
        return travel;
    }
    0.0
}

/// The dot's look at rest, as motion writes it: hidden, at the start of
/// the line or at its end once linked.
fn dot_style_of(phase: ConnectPhase, travel: f64) -> String {
    let is_linked = is_linked_phase(phase);
    let x = travel_of_linked(is_linked, travel);
    let transform = translate_of(x);
    format!("opacity:0;transform:{transform}")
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

/// One side of the handshake: a tile that swells as the link lands, and
/// its name.
#[component]
fn TileSide(name: &'static str, mark: Option<String>, children: Element) -> Element {
    rsx! {
        span { class: "flex w-20 flex-col items-center gap-1.5 @sm:w-28",
            span { class: "inline-flex", "data-ndekoui-settle": mark, {children} }
            span { class: "text-muted-foreground max-w-full truncate text-xs", "{name}" }
        }
    }
}

/// The agent's tile and the app's, with the line between them that a dot
/// runs once they connect.
#[component]
fn Handshake(agent: ConnectAgent, app_name: &'static str, phase: ConnectPhase) -> Element {
    let should_reduce_motion = use_prefers_reduced_motion();
    let id = use_id();
    let mut is_mounted = use_signal(|| false);
    let line = use_container_width(96.0);
    let room = line.width() - DOT_PX;
    let travel = room.max(0.0);
    let is_linked = is_linked_phase(phase);
    let mut seen_phase = use_signal(|| phase);
    let script_mark = id.clone();
    use_effect(use_reactive!(|phase, travel| {
        let seen = *seen_phase.peek();
        if seen == phase {
            return;
        }
        seen_phase.set(phase);
        let is_connecting = phase == ConnectPhase::Connecting;
        if !is_connecting {
            return;
        }
        let reduces = *should_reduce_motion.peek();
        if reduces {
            return;
        }
        let distance = travel.to_string();
        let marked = PLAY_HANDSHAKE.replace(MARK_SLOT, &script_mark);
        let script = marked.replace(TRAVEL_SLOT, &distance);
        // The script needs no answer: it runs on its own.
        let _ = document::eval(&script);
    }));
    let mark = is_mounted().then(|| id.clone());
    let agent_mark = mark.clone();
    let dot_mark = mark.clone();
    let dashed_tone = dashed_tone_of(is_linked);
    let dashed_class = cn(&[
        "border-foreground/25 absolute inset-x-0 top-0 border-t border-dashed transition-opacity duration-300",
        dashed_tone,
    ]);
    let scale = line_scale_of(is_linked);
    let solid_class = cn(&[
        "bg-primary absolute inset-x-0 top-0 h-px origin-left transition-[scale] duration-500 ease-(--ease-out-strong)",
        scale,
    ]);
    let dot_style = dot_style_of(phase, travel);
    let agent_color = series_color_of(agent.series);
    rsx! {
        div {
            "aria-hidden": "true",
            class: "flex items-start justify-center",
            onmounted: move |_| is_mounted.set(true),
            TileSide { name: agent.name, mark: agent_mark,
                MeshTile { seed: agent.name, color: agent_color, class: TILE }
            }
            span {
                class: "relative mt-6 h-px max-w-40 min-w-12 flex-1",
                "data-ndekoui-width": line.mark(),
                onmounted: move |event| line.on_mounted(event),
                span { class: dashed_class }
                span { class: solid_class }
                span {
                    style: dot_style,
                    class: "bg-primary absolute start-0 top-1/2 size-2 -translate-y-1/2 rounded-full",
                    "data-ndekoui-dot": dot_mark,
                }
            }
            TileSide { name: app_name, mark,
                CompanyMark { seed: app_name, class: TILE }
            }
        }
    }
}

/// One scope: its switch or lock, its title, what it allows, its risk, and
/// what stops working while it is off.
#[component]
fn ScopeRow(
    scope: AppScope,
    is_on: bool,
    is_locked: bool,
    is_pressed: bool,
    on_toggle: EventHandler<&'static str>,
) -> Element {
    let has_without = scope.without.is_some();
    let shows_without = has_without && !is_on;
    let pressed = row_pressed_of(is_pressed);
    let row_class = cn(&[
        "flex flex-col rounded-md px-2 py-2 transition-[background-color,scale] duration-150 ease-(--ease-out-strong)",
        pressed,
    ]);
    let tone = off_tone_of(is_on);
    let text_class = cn(&[
        "flex min-w-0 flex-1 flex-col gap-0.5 transition-opacity duration-150",
        tone,
    ]);
    let label = format!("Allow {}", scope.title);
    let without = scope.without.unwrap_or_default();
    rsx! {
        li { class: row_class,
            div { class: "flex items-start gap-3",
                span { class: "mt-0.5 flex h-5 w-8 shrink-0 items-center justify-center",
                    if scope.is_optional {
                        Switch {
                            checked: is_on,
                            disabled: is_locked,
                            on_checked_change: move |_| on_toggle.call(scope.id),
                            aria_label: label,
                        }
                    } else {
                        LockIcon { class: "text-muted-foreground size-3.5" }
                        span { class: "sr-only", "Required" }
                    }
                }
                span { class: text_class,
                    span { class: "text-[13px] font-medium", "{scope.title}" }
                    span { class: "text-muted-foreground text-xs leading-5", "{scope.description}" }
                    RiskBadge { risk: scope.risk, class: "mt-1 @sm:hidden" }
                }
                RiskBadge { risk: scope.risk, class: "mt-0.5 hidden @sm:inline-flex" }
            }
            Fold { open: shows_without,
                p { class: "text-muted-foreground ps-11 pt-1 text-xs leading-5",
                    "Without it: {without}"
                }
            }
        }
    }
}

/// One face of the card, fading in or out as the other takes its place.
#[component]
fn FaceRow(content: Element, presence: PresenceRow) -> Element {
    let presence = use_row_presence(presence, fade_presence());
    rsx! {
        div {
            style: presence.style(),
            "data-ndekoui-pop": presence.pop_id(),
            "data-ndekoui-presence": presence.mark(),
            onmounted: move |event| presence.on_mounted(event),
            {content}
        }
    }
}

fn first_ids_of(defaults: Option<Vec<&'static str>>, scopes: &[AppScope]) -> Vec<&'static str> {
    let Some(given) = defaults else {
        return scopes.iter().map(|scope| scope.id).collect();
    };
    given
}

fn active_ids_of(scopes: &[AppScope], granted: &[&'static str]) -> Vec<&'static str> {
    scopes
        .iter()
        .filter(|scope| {
            let is_required = !scope.is_optional;
            let is_granted = granted.contains(&scope.id);
            is_required || is_granted
        })
        .map(|scope| scope.id)
        .collect()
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
    reset_token: u32,
    handle: ConnectAppHandle,
    pressed: Option<ConnectAppPress>,
    /// A demonstration is not read aloud.
    is_demonstrating: bool,
) -> Element {
    let first_ids = first_ids_of(default_granted_ids, &scopes);
    let starting_ids = first_ids.clone();
    let mut granted_ids = use_signal(|| starting_ids);
    let mut phase = use_signal(|| default_phase);
    let mut notice = use_signal(String::new);
    let mut seen_token = use_signal(|| reset_token);
    let title_id = use_id();
    let timeouts = use_timeouts();
    let view = view_of(phase());
    let view_key = view_key_of(&view).to_string();
    let hand_off = use_focus_hand_off(view_key);
    let active_ids = active_ids_of(&scopes, &granted_ids.read());
    let is_locked = phase() == ConnectPhase::Connecting;
    let labels = connect_labels_of(active_ids.len());
    use_effect(use_reactive!(|reset_token| {
        let seen = *seen_token.peek();
        if seen == reset_token {
            return;
        }
        seen_token.set(reset_token);
        timeouts.clear_all();
        granted_ids.set(first_ids.clone());
        phase.set(default_phase);
    }));
    let toggle_scopes = scopes.clone();
    let toggle_scope = use_callback(move |scope_id: &'static str| {
        let found = toggle_scopes.iter().find(|scope| scope.id == scope_id);
        let is_optional = found.is_some_and(|scope| scope.is_optional);
        let can_toggle = is_optional && !is_locked;
        if !can_toggle {
            return;
        }
        granted_ids.with_mut(|current| toggled(current, scope_id));
    });
    let granted_count = active_ids.len();
    let connect = use_callback(move |_: ()| {
        let is_asking = *phase.peek() == ConnectPhase::Asking;
        if !is_asking {
            return;
        }
        phase.set(ConnectPhase::Connecting);
        notice.set(format!("Connecting to {app_name}"));
        let land = move || {
            hand_off.mark_if_focus_inside();
            phase.set(ConnectPhase::Connected);
            let scopes_word = count_of(granted_count, "scope", None);
            notice.set(format!("Connected to {app_name} with {scopes_word}"));
        };
        timeouts.schedule(land, HANDSHAKE_MS);
    });
    let disconnect = use_callback(move |_: ()| {
        hand_off.mark_if_focus_inside();
        phase.set(ConnectPhase::Asking);
        notice.set(format!("Disconnected from {app_name}"));
    });
    let decline = move |_: MouseEvent| {
        hand_off.mark_if_focus_inside();
        phase.set(ConnectPhase::Declined);
        notice.set(format!("{app_name} was not connected"));
    };
    let reconsider = use_callback(move |_: ()| {
        hand_off.mark_if_focus_inside();
        phase.set(ConnectPhase::Asking);
    });
    let mut kept = handle.actions;
    kept.set(Some(ConnectActions {
        toggle_scope,
        connect,
        disconnect,
    }));
    let faces = use_swap(&view, view_key_of);
    let rows = faces.rows();
    let is_disconnect_pressed = pressed == Some(ConnectAppPress::Disconnect);
    let is_connect_pressed = pressed == Some(ConnectAppPress::Connect);
    let connect_class = pressed_solid_of(is_connect_pressed);
    let connect_state = connect_state_of(phase());
    let scopes_word = count_of(active_ids.len(), "scope", None);
    let current_notice = notice();
    let message = spoken_unless(is_demonstrating, &current_notice).to_string();
    let content_of = move |face: ConnectView| match face {
        ConnectView::Connected => rsx! {
            SettledLine {
                icon: rsx! {
                    DrawnCheck { tone: DrawnCheckTone::Success, entrance: DrawnCheckEntrance::Draw }
                },
                action_label: "Disconnect",
                action_icon: rsx! {
                    XIcon {}
                },
                on_action: disconnect,
                is_action_pressed: is_disconnect_pressed,
                class: "pt-3",
                span { class: "font-medium", "Connected, {scopes_word}" }
                span { class: "text-muted-foreground", " for {agent.name} in {app_name}" }
            }
        },
        ConnectView::Declined => rsx! {
            SettledLine {
                icon: rsx! {
                    XIcon { class: "text-muted-foreground size-4" }
                },
                action_label: "Reconsider",
                action_icon: rsx! {
                    RotateCcwIcon {}
                },
                on_action: reconsider,
                class: "pt-3",
                span { class: "text-muted-foreground",
                    "Not connected, {agent.name} will not use {app_name}"
                }
            }
        },
        ConnectView::Asking => rsx! {
            div {
                role: "group",
                "aria-labelledby": title_id.clone(),
                class: "flex flex-col gap-3 p-4",
                div { class: "flex flex-col gap-1 text-center",
                    p {
                        id: title_id.clone(),
                        class: "text-sm font-medium text-balance",
                        "{agent.name} wants to connect to {app_name}"
                    }
                    p { class: "text-muted-foreground text-xs", "Switch off what it should not do" }
                }
                ul {
                    "aria-label": "Permissions asked",
                    class: "bg-foreground/[0.04] flex flex-col gap-0.5 rounded-lg p-1",
                    for scope in scopes.iter().copied() {
                        ScopeRow {
                            key: "{scope.id}",
                            scope,
                            is_on: active_ids.contains(&scope.id),
                            is_locked,
                            is_pressed: pressed == Some(ConnectAppPress::Scope(scope.id)),
                            on_toggle: toggle_scope,
                        }
                    }
                }
                div { class: "flex flex-wrap items-center gap-2",
                    MorphButton {
                        r#type: "button",
                        size: ButtonSize::Sm,
                        state: connect_state,
                        labels: labels.clone(),
                        onclick: move |_| connect.call(()),
                        class: connect_class,
                    }
                    Button {
                        r#type: "button",
                        size: ButtonSize::Sm,
                        variant: ButtonVariant::Outline,
                        disabled: is_locked,
                        onclick: decline,
                        "Not now"
                    }
                }
            }
        },
    };
    rsx! {
        div {
            class: "surface-raised @container overflow-hidden rounded-xl",
            "data-ndekoui-hand-off": hand_off.mark(),
            onmounted: move |event| hand_off.on_mounted(event),
            div { class: "px-4 pt-5",
                Handshake { agent, app_name, phase: phase() }
            }
            AnimatedSize {
                for row in rows {
                    FaceRow {
                        key: "{row.key}",
                        content: content_of(row.item),
                        presence: row.presence,
                    }
                }
            }
            LiveRegion { message }
        }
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
fn ConnectDemo(is_resting: bool) -> Element {
    let mut round = use_signal(|| 0_u32);
    let card = use_connect_app_handle();
    let (pressed, press) = use_press::<ConnectAppPress>();
    let reset_demo = move || round += 1;
    let steps = vec![
        AutoplayStep::new(1600.0, move || press.call(ConnectAppPress::Scope("send"))),
        AutoplayStep::new(PRESS_LEAD, move || card.toggle_scope("send")),
        AutoplayStep::new(1900.0, move || press.call(ConnectAppPress::Connect)),
        AutoplayStep::new(PRESS_LEAD, move || card.connect()),
        AutoplayStep::new(4200.0, hold),
    ];
    let options = AutoplayOptions::new()
        .loop_after(1800.0)
        .on_reset(reset_demo);
    let demo = use_autoplay(steps, options);
    let kept = use_kept_height();
    rsx! {
        div {
            class: "flex min-h-[31rem] w-full max-w-[30rem] flex-col",
            "data-ndekoui-autoplay": demo.mark(),
            "data-ndekoui-kept-height": kept.mark(),
            onmounted: move |event| {
                demo.on_mounted(event.clone());
                kept.on_mounted(event);
            },
            ConnectApp {
                agent: REVIEWER,
                app_name: "Kasai Ledger",
                scopes: SCOPES.to_vec(),
                default_granted_ids: resting_ids_of(is_resting),
                default_phase: resting_phase_of(is_resting),
                reset_token: round(),
                handle: card,
                pressed: pressed(),
                is_demonstrating: demo.is_autoplaying(),
            }
        }
    }
}

/// An agent asking to connect to an app, with each permission's risk, a
/// switch for the optional ones, and a handshake once it connects. Under
/// reduced motion the card rests connected without sending invoices.
#[component]
pub fn Review17() -> Element {
    let should_reduce_motion = use_prefers_reduced_motion();
    let is_resting = should_reduce_motion();
    rsx! {
        ConnectDemo { key: "{is_resting}", is_resting }
    }
}
