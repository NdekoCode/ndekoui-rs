use gpui::{ClickEvent, Empty, Role};
use ndekoui_gpui::icons::{LockIcon, RotateCcwIcon, XIcon};
use ndekoui_gpui::motion::{EASE_IN_OUT, PresenceRow, use_row_presence, use_swap};
use ndekoui_gpui::prelude::*;
use ndekoui_gpui::time::now_ms;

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

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct AppScope {
    pub id: &'static str,
    pub title: &'static str,
    pub description: &'static str,
    pub risk: RiskLevel,
    pub is_optional: bool,
    pub without: Option<&'static str>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ConnectPhase {
    Asking,
    Connecting,
    Connected,
    Declined,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ConnectAppPress {
    Connect,
    Disconnect,
    Scope(&'static str),
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ConnectAgent {
    pub name: &'static str,
    pub series: SeriesSlot,
}

#[derive(Clone)]
struct ConnectActions {
    toggle_scope: Callback<&'static str>,
    connect: Callback<()>,
}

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
}

#[track_caller]
fn use_connect_app_handle(window: &mut Window, cx: &mut App) -> ConnectAppHandle {
    let actions = use_hook(window, cx, || CopyValue::new(None));
    ConnectAppHandle { actions }
}

const HANDSHAKE_MS: u64 = 1500;

const DOT_PX: f64 = 8.0;

const DOT_DELAY_MS: f64 = 200.0;

const DOT_MS: f64 = 800.0;

const FADE_IN_UNTIL: f64 = 0.12;

const FADE_OUT_FROM: f64 = 0.85;

const SETTLE_AT_MS: f64 = 1000.0;

const SETTLE_MS: f64 = 400.0;

const SWELL: f64 = 1.06;

fn tile_look() -> Look {
    Look::new().size_12().rounded(theme().radius_xl)
}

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

fn line_scale_of(is_linked: bool) -> Look {
    if is_linked {
        return Look::new().scale_x(1.0);
    }
    Look::new().scale_x(0.0)
}

fn dashed_tone_of(is_linked: bool) -> Look {
    if is_linked {
        return Look::new().opacity(0.0);
    }
    Look::new().opacity(1.0)
}

/// The time since the handshake began, while it still plays.
#[track_caller]
fn use_handshake_time(window: &mut Window, cx: &mut App, phase: ConnectPhase) -> Option<f64> {
    let is_still = use_prefers_reduced_motion(window, cx)();
    let seen_phase = use_hook(window, cx, || CopyValue::new(phase));
    let started_at = use_hook(window, cx, || CopyValue::new(None::<f64>));
    let now = now_ms();
    let has_changed = seen_phase.get() != phase;
    seen_phase.set(phase);
    let begins = has_changed && phase == ConnectPhase::Connecting;
    if begins && !is_still {
        started_at.set(Some(now));
    }
    let elapsed = now - started_at.get()?;
    let is_over = elapsed >= SETTLE_AT_MS + SETTLE_MS;
    if is_over || is_still {
        started_at.set(None);
        return None;
    }
    window.request_animation_frame();
    Some(elapsed)
}

fn eased_between(from: f64, to: f64, progress: f64) -> f64 {
    let share = EASE_IN_OUT.ease(progress.clamp(0.0, 1.0));
    from + (to - from) * share
}

/// The dot is only there while it crosses the line.
fn dot_look_at(elapsed: Option<f64>, travel: f64) -> Look {
    let since_start = elapsed.map(|elapsed| elapsed - DOT_DELAY_MS);
    let progress = since_start.map_or(0.0, |since| since / DOT_MS);
    let is_crossing = (0.0..1.0).contains(&progress);
    if !is_crossing {
        return Look::new().opacity(0.0);
    }
    let x = eased_between(0.0, travel, progress);
    let leaving = (progress - FADE_OUT_FROM) / (1.0 - FADE_OUT_FROM);
    let entering = eased_between(0.0, 1.0, progress / FADE_IN_UNTIL);
    let staying = eased_between(1.0, 0.0, leaving);
    let opacity = entering.min(staying);
    Look::new()
        .translate_x(px(x as f32))
        .opacity(opacity as f32)
}

/// Both tiles swell a little when the dot lands.
fn swell_at(elapsed: Option<f64>) -> f32 {
    let since_landing = elapsed.map_or(0.0, |elapsed| elapsed - SETTLE_AT_MS);
    let progress = since_landing / SETTLE_MS;
    let is_swelling = (0.0..1.0).contains(&progress);
    if !is_swelling {
        return 1.0;
    }
    let half = progress * 2.0;
    if half < 1.0 {
        return eased_between(1.0, SWELL, half) as f32;
    }
    eased_between(SWELL, 1.0, half - 1.0) as f32
}

fn row_pressed_of(is_pressed: bool) -> Look {
    if is_pressed {
        return Look::new()
            .scale(0.985)
            .bg(theme().foreground.opacity(0.06));
    }
    Look::new()
}

fn off_tone_of(is_on: bool) -> Look {
    if is_on {
        return Look::new();
    }
    Look::new().opacity(0.6)
}

struct TileSide {
    key: Key,
    scale: f32,
    name: &'static str,
    children: Vec<AnyElement>,
}

component!(TileSide);

impl TileSide {
    #[track_caller]
    pub fn new() -> Self {
        Self {
            key: Key::here(),
            scale: 1.0,
            name: "",
            children: Vec::new(),
        }
    }

    pub fn name(mut self, name: &'static str) -> Self {
        self.name = name;
        self
    }

    pub fn scale(mut self, scale: f32) -> Self {
        self.scale = scale;
        self
    }
}

impl ParentElement for TileSide {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.children.extend(elements);
    }
}

impl RenderOnce for TileSide {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self {
            scale,
            name,
            children,
            ..
        } = self;

        div()
            .look(
                Look::new()
                    .flex()
                    .w_20()
                    .flex_col()
                    .items_center()
                    .gap_1p5()
                    .at_container(px(384.0), |look| look.w(rems(7.0))),
            )
            .child(
                div()
                    .look(Look::new().flex().scale(scale))
                    .children(children),
            )
            .child(
                div()
                    .look(
                        Look::new()
                            .text_color(theme().muted_foreground)
                            .max_w_full()
                            .truncate()
                            .text_xs()
                            .line_height(rems(1.0)),
                    )
                    .child(name),
            )
    }
}

struct Handshake {
    key: Key,
    agent: ConnectAgent,
    app_name: &'static str,
    phase: ConnectPhase,
}

component!(Handshake);

impl Handshake {
    #[track_caller]
    pub fn new(agent: ConnectAgent, phase: ConnectPhase) -> Self {
        Self {
            key: Key::here(),
            agent,
            app_name: "",
            phase,
        }
    }

    pub fn app_name(mut self, app_name: &'static str) -> Self {
        self.app_name = app_name;
        self
    }
}

impl RenderOnce for Handshake {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            agent,
            app_name,
            phase,
            ..
        } = self;

        let line = use_container_width(window, cx, 96.0);
        let room = line.width() - DOT_PX;
        let travel = room.max(0.0);
        let is_linked = is_linked_phase(phase);
        let dashed_tone = dashed_tone_of(is_linked);
        let dashed_look = cn([
            Look::new()
                .border_color(theme().foreground.opacity(0.25))
                .absolute()
                .left_0()
                .right_0()
                .top_0()
                .border_t_1()
                .border_dashed()
                .transition(Moves::OPACITY, 300, Curve::Default),
            dashed_tone,
        ]);
        let scale = line_scale_of(is_linked);
        let solid_look = cn([
            Look::new()
                .bg(theme().primary)
                .absolute()
                .left_0()
                .right_0()
                .top_0()
                .h_px()
                .origin(0.0, 0.5)
                .transition(Moves::MOVE, 500, Curve::OutStrong),
            scale,
        ]);
        let elapsed = use_handshake_time(window, cx, phase);
        let dot_motion = dot_look_at(elapsed, travel);
        let swell = swell_at(elapsed);
        let agent_color = series_color_of(agent.series);
        div()
            .look(Look::new().flex().items_start().justify_center())
            .child(
                TileSide::new().name(agent.name).scale(swell).child(
                    MeshTile::new()
                        .look(tile_look())
                        .seed(agent.name)
                        .color(agent_color),
                ),
            )
            .child(
                div()
                    .look(
                        Look::new()
                            .relative()
                            .mt_6()
                            .h_px()
                            .max_w_40()
                            .min_w_12()
                            .flex_1(),
                    )
                    .child(div().look(dashed_look))
                    .child(div().look(solid_look))
                    .child(
                        div().look(cn([
                            Look::new()
                                .bg(theme().primary)
                                .absolute()
                                .left_0()
                                .top_1_2()
                                .mt(px(-4.0))
                                .size_2()
                                .rounded_full(),
                            dot_motion,
                        ])),
                    )
                    .child(line.probe()),
            )
            .child(
                TileSide::new()
                    .name(app_name)
                    .scale(swell)
                    .child(CompanyMark::new().look(tile_look()).seed(app_name)),
            )
    }
}

struct ScopeRow {
    key: Key,
    scope: AppScope,
    is_on: bool,
    is_locked: bool,
    is_pressed: bool,
    on_toggle: EventHandler<&'static str>,
}

component!(ScopeRow);

impl ScopeRow {
    #[track_caller]
    pub fn new(scope: AppScope) -> Self {
        Self {
            key: Key::here(),
            scope,
            is_on: false,
            is_locked: false,
            is_pressed: false,
            on_toggle: Callback::new(|_| {}),
        }
    }

    pub fn is_on(mut self, is_on: bool) -> Self {
        self.is_on = is_on;
        self
    }

    pub fn is_locked(mut self, is_locked: bool) -> Self {
        self.is_locked = is_locked;
        self
    }

    pub fn is_pressed(mut self, is_pressed: bool) -> Self {
        self.is_pressed = is_pressed;
        self
    }

    pub fn on_toggle(mut self, on_toggle: impl Fn(&'static str) + 'static) -> Self {
        self.on_toggle = Callback::new(on_toggle);
        self
    }
}

impl RenderOnce for ScopeRow {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self {
            scope,
            is_on,
            is_locked,
            is_pressed,
            on_toggle,
            ..
        } = self;

        let has_without = scope.without.is_some();
        let shows_without = has_without && !is_on;
        let pressed = row_pressed_of(is_pressed);
        let row_look = cn([
            Look::new()
                .flex()
                .flex_col()
                .rounded(theme().radius_md)
                .px_2()
                .py_2()
                .transition(Moves::COLORS | Moves::MOVE, 150, Curve::OutStrong),
            pressed,
        ]);
        let tone = off_tone_of(is_on);
        let text_look = cn([
            Look::new()
                .flex()
                .min_w_0()
                .flex_1()
                .flex_col()
                .gap_0p5()
                .transition(Moves::OPACITY, 150, Curve::Default),
            tone,
        ]);
        let label = format!("Allow {}", scope.title);
        let without = scope.without.unwrap_or_default();
        div()
            .look(row_look)
            .role(Role::ListItem)
            .child(
                div()
                    .look(Look::new().flex().items_start().gap_3())
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .mt_0p5()
                                    .flex()
                                    .h_5()
                                    .w_8()
                                    .flex_shrink_0()
                                    .items_center()
                                    .justify_center(),
                            )
                            .map(|parent| {
                                if scope.is_optional {
                                    return parent.child(
                                        Switch::new()
                                            .checked(is_on)
                                            .disabled(is_locked)
                                            .on_checked_change(move |_| on_toggle.call(scope.id))
                                            .aria_label(label),
                                    );
                                }
                                parent
                                    .child(LockIcon::new().look(
                                        Look::new().text_color(theme().muted_foreground).size_3p5(),
                                    ))
                                    .child(div().look(Look::new().sr_only()).child("Required"))
                            }),
                    )
                    .child(
                        div()
                            .look(text_look)
                            .child(
                                div()
                                    .look(
                                        Look::new()
                                            .text_size(px(13.0))
                                            .font_weight(FontWeight::MEDIUM),
                                    )
                                    .child(scope.title),
                            )
                            .child(
                                div()
                                    .look(
                                        Look::new()
                                            .text_color(theme().muted_foreground)
                                            .text_xs()
                                            .line_height(rems(1.25)),
                                    )
                                    .child(scope.description),
                            )
                            .child(
                                RiskBadge::new(scope.risk).look(
                                    Look::new()
                                        .mt_1()
                                        .at_container(px(384.0), |look| look.hidden()),
                                ),
                            ),
                    )
                    .child(
                        RiskBadge::new(scope.risk).look(
                            Look::new()
                                .mt_0p5()
                                .hidden()
                                .at_container(px(384.0), |look| look.flex()),
                        ),
                    ),
            )
            .child(
                Fold::new().open(shows_without).child(
                    div()
                        .look(
                            Look::new()
                                .text_color(theme().muted_foreground)
                                .pl_11()
                                .pt_1()
                                .text_xs()
                                .line_height(rems(1.25)),
                        )
                        .child(format!("Without it: {without}")),
                ),
            )
    }
}

struct FaceRow {
    key: Key,
    content: AnyElement,
    presence: PresenceRow,
}

component!(FaceRow);

impl FaceRow {
    #[track_caller]
    pub fn new(presence: PresenceRow) -> Self {
        Self {
            key: Key::here(),
            content: Empty.into_any_element(),
            presence,
        }
    }

    pub fn content(mut self, content: impl IntoElement) -> Self {
        self.content = content.into_any_element();
        self
    }
}

impl RenderOnce for FaceRow {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            content, presence, ..
        } = self;

        let presence = use_row_presence(window, cx, presence, fade_presence());
        div().look(presence.look()).child(content).carried(presence)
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

struct ConnectApp {
    key: Key,
    agent: ConnectAgent,
    app_name: &'static str,
    scopes: Vec<AppScope>,
    default_granted_ids: Option<Vec<&'static str>>,
    default_phase: ConnectPhase,
    reset_token: u32,
    handle: ConnectAppHandle,
    pressed: Option<ConnectAppPress>,
    is_demonstrating: bool,
}

component!(ConnectApp);

impl ConnectApp {
    #[track_caller]
    pub fn new(
        agent: ConnectAgent,
        scopes: Vec<AppScope>,
        default_phase: ConnectPhase,
        handle: ConnectAppHandle,
    ) -> Self {
        Self {
            key: Key::here(),
            agent,
            app_name: "",
            scopes,
            default_granted_ids: None,
            default_phase,
            reset_token: 0,
            handle,
            pressed: None,
            is_demonstrating: false,
        }
    }

    pub fn app_name(mut self, app_name: &'static str) -> Self {
        self.app_name = app_name;
        self
    }

    pub fn default_granted_ids(mut self, default_granted_ids: Vec<&'static str>) -> Self {
        self.default_granted_ids = Some(default_granted_ids);
        self
    }

    pub fn reset_token(mut self, reset_token: u32) -> Self {
        self.reset_token = reset_token;
        self
    }

    pub fn pressed(mut self, pressed: ConnectAppPress) -> Self {
        self.pressed = Some(pressed);
        self
    }

    pub fn is_demonstrating(mut self, is_demonstrating: bool) -> Self {
        self.is_demonstrating = is_demonstrating;
        self
    }
}

impl RenderOnce for ConnectApp {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            agent,
            app_name,
            scopes,
            default_granted_ids,
            default_phase,
            reset_token,
            handle,
            pressed,
            is_demonstrating,
            ..
        } = self;

        let first_ids = first_ids_of(default_granted_ids, &scopes);
        let starting_ids = first_ids.clone();
        let granted_ids = use_signal(window, cx, || starting_ids);
        let phase = use_signal(window, cx, || default_phase);
        let notice = use_signal(window, cx, String::new);
        let seen_token = use_signal(window, cx, || reset_token);
        let timeouts = use_timeouts(window, cx);
        let view = view_of(phase());
        let view_key = view_key_of(&view).to_string();
        let hand_off = use_focus_hand_off(window, cx, view_key);
        let active_ids = active_ids_of(&scopes, &granted_ids.read());
        let is_locked = phase() == ConnectPhase::Connecting;
        let labels = connect_labels_of(active_ids.len());
        use_reactive_effect(window, cx, (reset_token,), move |(reset_token,)| {
            let seen = *seen_token.peek();
            if seen == reset_token {
                return;
            }
            seen_token.set(reset_token);
            timeouts.clear_all();
            granted_ids.set(first_ids.clone());
            phase.set(default_phase);
        });
        let toggle_scopes = scopes.clone();
        let toggle_scope = use_callback(window, cx, move |scope_id: &'static str| {
            let found = toggle_scopes.iter().find(|scope| scope.id == scope_id);
            let is_optional = found.is_some_and(|scope| scope.is_optional);
            let can_toggle = is_optional && !is_locked;
            if !can_toggle {
                return;
            }
            granted_ids.with_mut(|current| toggled(current, scope_id));
        });
        let granted_count = active_ids.len();
        let connect = use_callback(window, cx, move |_: ()| {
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
        let disconnect = use_callback(window, cx, move |_: ()| {
            hand_off.mark_if_focus_inside();
            phase.set(ConnectPhase::Asking);
            notice.set(format!("Disconnected from {app_name}"));
        });
        let decline = move |_: ClickEvent| {
            hand_off.mark_if_focus_inside();
            phase.set(ConnectPhase::Declined);
            notice.set(format!("{app_name} was not connected"));
        };
        let reconsider = use_callback(window, cx, move |_: ()| {
            hand_off.mark_if_focus_inside();
            phase.set(ConnectPhase::Asking);
        });
        let kept = handle.actions;
        kept.set(Some(ConnectActions {
            toggle_scope: toggle_scope.clone(),
            connect: connect.clone(),
        }));
        let faces = use_swap(window, cx, &view, view_key_of);
        let rows = faces.rows();
        let is_disconnect_pressed = pressed == Some(ConnectAppPress::Disconnect);
        let is_connect_pressed = pressed == Some(ConnectAppPress::Connect);
        let connect_look = pressed_solid_of(is_connect_pressed);
        let connect_state = connect_state_of(phase());
        let scopes_word = count_of(active_ids.len(), "scope", None);
        let current_notice = notice();
        let message = spoken_unless(is_demonstrating, &current_notice).to_string();
        let content_of = move |face: ConnectView| match face {
            ConnectView::Connected => SettledLine::new()
                .look(Look::new().pt_3())
                .icon(
                    DrawnCheck::new()
                        .tone(DrawnCheckTone::Success)
                        .entrance(DrawnCheckEntrance::Draw)
                        .into_any_element(),
                )
                .action_label("Disconnect")
                .action_icon(XIcon::new().into_any_element())
                .on_action({
                    let disconnect = disconnect.clone();
                    move |event| disconnect.call(event)
                })
                .is_action_pressed(is_disconnect_pressed)
                .child(
                    div()
                        .look(Look::new().font_weight(FontWeight::MEDIUM))
                        .child(format!("Connected, {scopes_word}")),
                )
                .child(
                    div()
                        .look(Look::new().text_color(theme().muted_foreground))
                        .child(format!(" for {} in {app_name}", agent.name)),
                )
                .into_any_element(),
            ConnectView::Declined => SettledLine::new()
                .look(Look::new().pt_3())
                .icon(
                    XIcon::new()
                        .look(Look::new().text_color(theme().muted_foreground).size_4())
                        .into_any_element(),
                )
                .action_label("Reconsider")
                .action_icon(RotateCcwIcon::new().into_any_element())
                .on_action({
                    let reconsider = reconsider.clone();
                    move |event| reconsider.call(event)
                })
                .child(
                    div()
                        .look(Look::new().text_color(theme().muted_foreground))
                        .child(format!(
                            "Not connected, {} will not use {app_name}",
                            agent.name
                        )),
                )
                .into_any_element(),
            ConnectView::Asking => div()
                .look(Look::new().flex().flex_col().gap_3().p_4())
                .role(Role::Group)
                .aria_label(format!("{} wants to connect to {app_name}", agent.name))
                .child(
                    div()
                        .look(Look::new().flex().flex_col().gap_1().text_center())
                        .child(
                            div()
                                .look(
                                    Look::new()
                                        .text_sm()
                                        .line_height(rems(1.25))
                                        .font_weight(FontWeight::MEDIUM)
                                        .balance(),
                                )
                                .child(format!("{} wants to connect to {app_name}", agent.name)),
                        )
                        .child(
                            div()
                                .look(
                                    Look::new()
                                        .text_color(theme().muted_foreground)
                                        .text_xs()
                                        .line_height(rems(1.0)),
                                )
                                .child("Switch off what it should not do"),
                        ),
                )
                .child(
                    div()
                        .look(
                            Look::new()
                                .bg(theme().foreground.opacity(0.04))
                                .flex()
                                .flex_col()
                                .gap_0p5()
                                .rounded(theme().radius_lg)
                                .p_1(),
                        )
                        .role(Role::List)
                        .aria_label("Permissions asked")
                        .children(scopes.iter().copied().map(|scope| {
                            ScopeRow::new(scope)
                                .key(scope.id)
                                .is_on(active_ids.contains(&scope.id))
                                .is_locked(is_locked)
                                .is_pressed(pressed == Some(ConnectAppPress::Scope(scope.id)))
                                .on_toggle({
                                    let toggle_scope = toggle_scope.clone();
                                    move |event| toggle_scope.call(event)
                                })
                        })),
                )
                .child(
                    div()
                        .look(Look::new().flex().flex_wrap().items_center().gap_2())
                        .child(
                            MorphButton::new()
                                .look(connect_look.clone())
                                .r#type("button")
                                .size(ButtonSize::Sm)
                                .state(connect_state)
                                .labels(labels.clone())
                                .on_click({
                                    let connect = connect.clone();
                                    move |_| connect.call(())
                                }),
                        )
                        .child(
                            Button::new()
                                .r#type("button")
                                .size(ButtonSize::Sm)
                                .variant(ButtonVariant::Outline)
                                .disabled(is_locked)
                                .on_click(decline)
                                .child("Not now"),
                        ),
                )
                .into_any_element(),
        };
        div()
            .look(
                Look::new()
                    .surface_raised()
                    .container()
                    .overflow_hidden()
                    .rounded(theme().radius_xl),
            )
            .track_focus(&hand_off.focus_scope())
            .child(
                div()
                    .look(Look::new().px_4().pt_5())
                    .child(Handshake::new(agent, phase()).app_name(app_name)),
            )
            .child(AnimatedSize::new().children(rows.into_iter().map(|row| {
                FaceRow::new(row.presence)
                    .key(row.key)
                    .content(content_of(row.item))
            })))
            .child(LiveRegion::new().message(message))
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

struct ConnectDemo {
    key: Key,
    is_resting: bool,
}

component!(ConnectDemo);

impl ConnectDemo {
    #[track_caller]
    pub fn new() -> Self {
        Self {
            key: Key::here(),
            is_resting: false,
        }
    }

    pub fn is_resting(mut self, is_resting: bool) -> Self {
        self.is_resting = is_resting;
        self
    }
}

impl RenderOnce for ConnectDemo {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self { is_resting, .. } = self;

        let round = use_signal(window, cx, || 0_u32);
        let card = use_connect_app_handle(window, cx);
        let (pressed, press) = use_press::<ConnectAppPress>(window, cx);
        let reset_demo = move || *round.write() += 1;
        let steps = vec![
            AutoplayStep::new(1600.0, {
                let press = press.clone();
                move || press.call(ConnectAppPress::Scope("send"))
            }),
            AutoplayStep::new(PRESS_LEAD, move || card.toggle_scope("send")),
            AutoplayStep::new(1900.0, move || press.call(ConnectAppPress::Connect)),
            AutoplayStep::new(PRESS_LEAD, move || card.connect()),
            AutoplayStep::new(4200.0, hold),
        ];
        let options = AutoplayOptions::new()
            .loop_after(1800.0)
            .on_reset(reset_demo);
        let demo = use_autoplay(window, cx, steps, options);
        let kept = use_kept_height(window, cx);
        div()
            .look(cn([
                Look::new()
                    .flex()
                    .min_h(rems(31.0))
                    .w_full()
                    .max_w(rems(30.0))
                    .flex_col(),
                Look::new().min_h(kept.min_height()),
            ]))
            .child(
                ConnectApp::new(
                    REVIEWER,
                    SCOPES.to_vec(),
                    resting_phase_of(is_resting),
                    card,
                )
                .app_name("Kasai Ledger")
                .when_some(resting_ids_of(is_resting), |parent, default_granted_ids| {
                    parent.default_granted_ids(default_granted_ids)
                })
                .reset_token(round())
                .when_some(pressed(), |parent, pressed| parent.pressed(pressed))
                .is_demonstrating(demo.is_autoplaying()),
            )
            .child(demo.probe())
            .child(kept.probe())
    }
}

pub struct Review17 {
    key: Key,
}

component!(Review17);
ndekoui_gpui::default_new!(Review17);

#[allow(dead_code)]
impl Review17 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for Review17 {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let should_reduce_motion = use_prefers_reduced_motion(window, cx);
        let is_resting = should_reduce_motion();
        ConnectDemo::new()
            .key(is_resting.to_string())
            .is_resting(is_resting)
    }
}
