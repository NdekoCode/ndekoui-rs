use gpui::{Empty, KeyDownEvent, Role};
use ndekoui_gpui::control::prevent_default;
use ndekoui_gpui::html;
use ndekoui_gpui::html::WebKey;
use ndekoui_gpui::icons::{
    CheckIcon, CircleAlertIcon, CircleXIcon, RotateCcwIcon, ShieldCheckIcon, TriangleAlertIcon,
};
use ndekoui_gpui::motion::{PresenceRow, use_row_presence, use_swap};
use ndekoui_gpui::prelude::*;

use crate::components::hooks::use_autoplay::{AutoplayOptions, AutoplayStep, use_autoplay};
use crate::components::hooks::use_kept_height::use_kept_height;
use crate::components::hooks::use_timeouts::use_timeouts;
use crate::components::lib::agent_run::{
    ApprovalRequest, ApprovalScope, ApprovalStatus, RiskLevel, SeriesSlot, series_color_of,
};
use crate::components::lib::demonstration::{
    PRESS_LEAD_MS, hold, pressed_quiet_of, pressed_solid_of, spoken_unless, use_press,
};
use crate::components::lib::motion_presets::fade_presence;
use crate::components::ui::animated_size::AnimatedSize;
use crate::components::ui::badge::{Badge, BadgeVariant};
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::components::ui::chat_motion::Fold;
use crate::components::ui::chip::Chip;
use crate::components::ui::copy_button::CopyButton;
use crate::components::ui::kbd::Kbd;
use crate::components::ui::live_duration::ClockGate;
use crate::components::ui::live_region::LiveRegion;
use crate::components::ui::segments::{Segment, Segments};

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct PermissionAgent {
    pub name: &'static str,
    pub series: SeriesSlot,
}

#[derive(Clone, Debug, PartialEq)]
pub struct PermissionEntry {
    pub request: ApprovalRequest,
    pub agent: PermissionAgent,
    pub tool: &'static str,
    pub why: &'static str,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PermissionDecision {
    Allowed,
    Denied,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PermissionPress {
    Allow,
    Deny,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct PermissionResult {
    pub decision: PermissionDecision,
    pub scope: ApprovalScope,
}

#[derive(Clone)]
struct CardActions {
    pick_scope: Callback<ApprovalScope>,
    allow: Callback<()>,
    deny: Callback<()>,
}

#[derive(Clone, Copy, PartialEq)]
pub struct PermissionRequestHandle {
    actions: CopyValue<Option<CardActions>>,
}

impl PermissionRequestHandle {
    pub fn pick_scope(&self, scope: ApprovalScope) {
        let Some(actions) = self.actions.cloned() else {
            return;
        };
        actions.pick_scope.call(scope);
    }

    pub fn allow(&self) {
        let Some(actions) = self.actions.cloned() else {
            return;
        };
        actions.allow.call(());
    }

    pub fn deny(&self) {
        let Some(actions) = self.actions.cloned() else {
            return;
        };
        actions.deny.call(());
    }
}

#[track_caller]
pub fn use_permission_request_handle(window: &mut Window, cx: &mut App) -> PermissionRequestHandle {
    let actions = use_hook(window, cx, || CopyValue::new(None));
    PermissionRequestHandle { actions }
}

const SCOPES: [(ApprovalScope, &str); 3] = [
    (ApprovalScope::Once, "Once"),
    (ApprovalScope::Session, "This session"),
    (ApprovalScope::Always, "Always"),
];

fn segments_of() -> Vec<Segment> {
    SCOPES
        .iter()
        .map(|(scope, label)| Segment::new(scope.name(), *label))
        .collect()
}

fn scope_named(name: &str) -> ApprovalScope {
    match name {
        "session" => ApprovalScope::Session,
        "always" => ApprovalScope::Always,
        _ => ApprovalScope::Once,
    }
}

fn scope_words_of(scope: ApprovalScope) -> &'static str {
    match scope {
        ApprovalScope::Once => "once",
        ApprovalScope::Session => "for this session",
        ApprovalScope::Always => "always, in every session",
    }
}

fn risk_label_of(risk: RiskLevel) -> &'static str {
    match risk {
        RiskLevel::Low => "Low risk",
        RiskLevel::Medium => "Medium risk",
        RiskLevel::High => "High risk",
    }
}

fn risk_variant_of(risk: RiskLevel) -> BadgeVariant {
    match risk {
        RiskLevel::Low => BadgeVariant::Success,
        RiskLevel::Medium => BadgeVariant::Warning,
        RiskLevel::High => BadgeVariant::Destructive,
    }
}

fn risk_icon_of(risk: RiskLevel) -> AnyElement {
    match risk {
        RiskLevel::Low => ShieldCheckIcon::new().into_any_element(),
        RiskLevel::Medium => TriangleAlertIcon::new().into_any_element(),
        RiskLevel::High => CircleAlertIcon::new().into_any_element(),
    }
}

fn command_of(entry: &PermissionEntry) -> String {
    entry.request.command.clone().unwrap_or_default()
}

fn result_line_of(decision: PermissionDecision, scope: ApprovalScope, agent_name: &str) -> String {
    if decision == PermissionDecision::Denied {
        return format!("denied, {agent_name} will not run it");
    }
    let words = scope_words_of(scope);
    format!("allowed {words}")
}

struct ResultLine {
    key: Key,
    entry: PermissionEntry,
    result: PermissionResult,
}

component!(ResultLine);

impl ResultLine {
    #[track_caller]
    pub fn new(entry: PermissionEntry, result: PermissionResult) -> Self {
        Self {
            key: Key::here(),
            entry,
            result,
        }
    }
}

impl RenderOnce for ResultLine {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self { entry, result, .. } = self;

        let is_allowed = result.decision == PermissionDecision::Allowed;
        let line = result_line_of(result.decision, result.scope, entry.agent.name);
        let command = command_of(&entry);
        div()
            .look(
                Look::new()
                    .flex()
                    .items_start()
                    .gap_2p5()
                    .p_3p5()
                    .text_size(px(13.0)),
            )
            .when(is_allowed, |parent| {
                parent.child(
                    CheckIcon::new().look(
                        Look::new()
                            .text_color(theme().success_foreground)
                            .mt_0p5()
                            .size_4()
                            .flex_shrink_0(),
                    ),
                )
            })
            .when(!is_allowed, |parent| {
                parent.child(
                    CircleXIcon::new().look(
                        Look::new()
                            .text_color(theme().muted_foreground)
                            .mt_0p5()
                            .size_4()
                            .flex_shrink_0(),
                    ),
                )
            })
            .child(
                html::inline()
                    .look(Look::new().min_w_0().line_height(rems(1.25)))
                    .child(
                        div()
                            .look(cn([
                                Look::new().font_family(MONO),
                                Look::new()
                                    .bg(theme().foreground.opacity(0.05))
                                    .rounded(theme().radius_sm)
                                    .px_1()
                                    .py_0p5()
                                    .font_family(MONO)
                                    .text_xs()
                                    .line_height(rems(1.0)),
                            ]))
                            .child(command),
                    )
                    .child(" ")
                    .child(
                        div()
                            .look(Look::new().text_color(theme().muted_foreground))
                            .child(line),
                    ),
            )
    }
}

struct RequestBody {
    key: Key,
    entry: PermissionEntry,
    scope: ApprovalScope,
    pressed: Option<PermissionPress>,
    on_scope_change: EventHandler<ApprovalScope>,
    on_allow: EventHandler<()>,
    on_deny: EventHandler<()>,
}

component!(RequestBody);

impl RequestBody {
    #[track_caller]
    pub fn new(entry: PermissionEntry, scope: ApprovalScope) -> Self {
        Self {
            key: Key::here(),
            entry,
            scope,
            pressed: None,
            on_scope_change: Callback::new(|_| {}),
            on_allow: Callback::new(|_| {}),
            on_deny: Callback::new(|_| {}),
        }
    }

    pub fn pressed(mut self, pressed: PermissionPress) -> Self {
        self.pressed = Some(pressed);
        self
    }

    pub fn on_scope_change(mut self, on_scope_change: impl Fn(ApprovalScope) + 'static) -> Self {
        self.on_scope_change = Callback::new(on_scope_change);
        self
    }

    pub fn on_allow(mut self, on_allow: impl Fn(()) + 'static) -> Self {
        self.on_allow = Callback::new(on_allow);
        self
    }

    pub fn on_deny(mut self, on_deny: impl Fn(()) + 'static) -> Self {
        self.on_deny = Callback::new(on_deny);
        self
    }
}

impl RenderOnce for RequestBody {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            entry,
            scope,
            pressed,
            on_scope_change,
            on_allow,
            on_deny,
            ..
        } = self;

        let warning_id = use_id(window, cx);
        let is_card_focused = use_signal(window, cx, || false);
        let risk = entry.request.risk;
        let command = command_of(&entry);
        let chip_color = series_color_of(entry.agent.series);
        let agent_name = entry.agent.name;
        let is_always = scope == ApprovalScope::Always;
        let is_allow_pressed = pressed == Some(PermissionPress::Allow);
        let is_deny_pressed = pressed == Some(PermissionPress::Deny);
        let allow_look = pressed_solid_of(is_allow_pressed);
        let deny_look = pressed_quiet_of(is_deny_pressed);
        let decide_from_keys = {
            let is_card_focused = is_card_focused.clone();
            let on_allow = on_allow.clone();
            let on_deny = on_deny.clone();
            move |event: KeyDownEvent| {
                let key = html::key_of(&event);
                if key == WebKey::Escape {
                    prevent_default();
                    on_deny.call(());
                    return;
                }
                let is_on_card = is_card_focused();
                let is_enter = key == WebKey::Enter;
                if is_enter && is_on_card {
                    prevent_default();
                    on_allow.call(());
                }
            }
        };
        let change_scope = move |name: String| {
            let next = scope_named(&name);
            on_scope_change.call(next);
        };
        html::tag()
            .look(
                Look::new()
                    .container()
                    .flex()
                    .flex_col()
                    .gap_3()
                    .rounded(theme().radius_xl)
                    .p_4()
                    .focus_visible(|look| look.ring(px(3.0), theme().ring.opacity(0.25))),
            )
            .role(Role::Group)
            .tabindex(0)
            .on_key_down(decide_from_keys)
            .on_focus({
                let is_card_focused = is_card_focused.clone();
                move |_| is_card_focused.set(true)
            })
            .on_blur(move |_| is_card_focused.set(false))
            .child(
                div()
                    .look(Look::new().flex().flex_wrap().items_center().gap_2())
                    .child(Chip::new().color(chip_color).child(agent_name))
                    .child(
                        html::inline()
                            .look(
                                Look::new()
                                    .text_color(theme().muted_foreground)
                                    .text_xs()
                                    .line_height(rems(1.0)),
                            )
                            .child("wants to use ")
                            .child(
                                div()
                                    .look(
                                        Look::new().text_color(theme().foreground).font_family(MONO),
                                    )
                                    .child(entry.tool),
                            ),
                    ),
            )
            .child(
                div()
                    .look(
                        Look::new()
                            .text_sm()
                            .line_height(rems(1.25))
                            .font_weight(FontWeight::MEDIUM)
                            .balance(),
                    )
                    .child(entry.request.title.clone()),
            )
            .child(
                div()
                    .look(
                        Look::new()
                            .bg(theme().foreground.opacity(0.04))
                            .flex()
                            .items_start()
                            .gap_2()
                            .rounded(theme().radius_lg)
                            .py_2()
                            .pl_3()
                            .pr_1p5(),
                    )
                    .child(
                        html::inline()
                            .look(
                                cn([
                                    Look::new().font_family(MONO),
                                    Look::new()
                                        .min_w_0()
                                        .flex_1()
                                        .py_0p5()
                                        .font_family(MONO)
                                        .text_xs()
                                        .line_height(rems(1.25)),
                                ]),
                            )
                            .child(
                                div()
                                    .look(
                                        Look::new()
                                            .text_color(theme().muted_foreground)
                                            .select_none(),
                                    )
                                    .data("aria-hidden", true)
                                    .child("$ "),
                            )
                            .child(command.clone()),
                    )
                    .child(
                        CopyButton::new().text(command.clone()).label("Copy the command"),
                    ),
            )
            .child(
                div()
                    .look(Look::new().flex().flex_col().gap_1p5())
                    .child(
                        Badge::new()
                            .variant(risk_variant_of(risk))
                            .child(risk_icon_of(risk))
                            .child(risk_label_of(risk)),
                    )
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .text_color(theme().muted_foreground)
                                    .text_xs()
                                    .line_height(rems(1.25)),
                            )
                            .child(entry.why),
                    ),
            )
            .child(
                div()
                    .look(Look::new().flex().flex_col().gap_1p5())
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .text_xs()
                                    .line_height(rems(1.0))
                                    .font_weight(FontWeight::MEDIUM),
                            )
                            .child("Allow it"),
                    )
                    .child(
                        Segments::new()
                            .look(
                                Look::new()
                                    .w_full()
                                    .at_container(px(384.0), |look| look.w_fit()),
                            )
                            .value(scope.name())
                            .segments(segments_of())
                            .on_value_change(change_scope)
                            .label("How long the permission lasts"),
                    )
                    .child(
                        Fold::new()
                            .open(is_always)
                            .id(warning_id)
                            .child(
                                div()
                                    .look(
                                        Look::new()
                                            .text_color(theme().warning_foreground)
                                            .flex()
                                            .items_start()
                                            .gap_1p5()
                                            .pt_1()
                                            .text_xs()
                                            .line_height(rems(1.25)),
                                    )
                                    .child(
                                        TriangleAlertIcon::new()
                                            .look(Look::new().mt_0p5().size_3p5().flex_shrink_0()),
                                    )
                                    .child(
                                        format!(
                                            "{agent_name} will run this command without asking, in this session and every next one, until you take it back in settings."
                                        ),
                                    ),
                            ),
                    ),
            )
            .child(
                div()
                    .look(Look::new().flex().flex_wrap().items_center().gap_2())
                    .child(
                        Button::new()
                            .look(allow_look)
                            .r#type("button")
                            .size(ButtonSize::Sm)
                            .on_click(move |_| on_allow.call(()))
                            .child("Allow")
                            .child(Kbd::new().look(Look::new().ml_0p5()).child("Enter")),
                    )
                    .child(
                        Button::new()
                            .look(deny_look)
                            .r#type("button")
                            .size(ButtonSize::Sm)
                            .variant(ButtonVariant::Outline)
                            .on_click(move |_| on_deny.call(()))
                            .child("Deny")
                            .child(Kbd::new().look(Look::new().ml_0p5()).child("Esc")),
                    )
                    .child(
                        div()
                            .look(Look::new().sr_only())
                            .child("Enter allows, Escape denies"),
                    ),
            )
    }
}

#[derive(Clone, Debug, PartialEq)]
struct PickedScope {
    entry_id: String,
    scope: ApprovalScope,
}

fn picked_of(entry: &PermissionEntry) -> PickedScope {
    let scope = entry.request.scope.unwrap_or(ApprovalScope::Once);
    let entry_id = entry.request.id.clone();
    PickedScope { entry_id, scope }
}

fn scope_of(picked: &PickedScope, entry: &PermissionEntry) -> ApprovalScope {
    let is_for_entry = picked.entry_id == entry.request.id;
    if is_for_entry {
        return picked.scope;
    }
    picked_of(entry).scope
}

#[derive(Clone, Debug, PartialEq)]
struct CardFace {
    entry: PermissionEntry,
    result: Option<PermissionResult>,
}

fn swap_key_of(face: &CardFace) -> String {
    let id = &face.entry.request.id;
    if face.result.is_some() {
        return format!("{id}-result");
    }
    format!("{id}-ask")
}

fn face_content_of(
    face: CardFace,
    scope: ApprovalScope,
    pressed: Option<PermissionPress>,
    on_scope_change: Callback<ApprovalScope>,
    on_allow: Callback<()>,
    on_deny: Callback<()>,
) -> AnyElement {
    if let Some(result) = face.result {
        return ResultLine::new(face.entry, result).into_any_element();
    }
    RequestBody::new(face.entry, scope)
        .when_some(pressed, |parent, pressed| parent.pressed(pressed))
        .on_scope_change(move |event| on_scope_change.call(event))
        .on_allow(move |event| on_allow.call(event))
        .on_deny(move |event| on_deny.call(event))
        .into_any_element()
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

pub struct PermissionRequestCard {
    key: Key,
    entry: PermissionEntry,
    result: Option<PermissionResult>,
    on_decide: EventHandler<PermissionResult>,
    handle: PermissionRequestHandle,
    pressed: Option<PermissionPress>,
}

component!(PermissionRequestCard);

#[allow(dead_code)]
impl PermissionRequestCard {
    #[track_caller]
    pub fn new(entry: PermissionEntry, handle: PermissionRequestHandle) -> Self {
        Self {
            key: Key::here(),
            entry,
            result: None,
            on_decide: Callback::new(|_| {}),
            handle,
            pressed: None,
        }
    }

    pub fn result(mut self, result: PermissionResult) -> Self {
        self.result = Some(result);
        self
    }

    pub fn on_decide(mut self, on_decide: impl Fn(PermissionResult) + 'static) -> Self {
        self.on_decide = Callback::new(on_decide);
        self
    }

    pub fn pressed(mut self, pressed: PermissionPress) -> Self {
        self.pressed = Some(pressed);
        self
    }
}

impl RenderOnce for PermissionRequestCard {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            entry,
            result,
            on_decide,
            handle,
            pressed,
            ..
        } = self;

        let picked = use_signal(window, cx, || picked_of(&entry));
        let scope = scope_of(&picked.read(), &entry);
        let entry_id = entry.request.id.clone();
        let change_scope = use_callback(window, cx, move |next: ApprovalScope| {
            let entry_id = entry_id.clone();
            picked.set(PickedScope {
                entry_id,
                scope: next,
            });
        });
        let allow = use_callback(window, cx, {
            let on_decide = on_decide.clone();
            let scope = scope.clone();
            move |_: ()| {
                on_decide.call(PermissionResult {
                    decision: PermissionDecision::Allowed,
                    scope,
                });
            }
        });
        let deny = use_callback(window, cx, {
            let scope = scope.clone();
            move |_: ()| {
                on_decide.call(PermissionResult {
                    decision: PermissionDecision::Denied,
                    scope,
                });
            }
        });
        let kept = handle.actions;
        kept.set(Some(CardActions {
            pick_scope: change_scope.clone(),
            allow: allow.clone(),
            deny: deny.clone(),
        }));
        let face = CardFace { entry, result };
        let faces = use_swap(window, cx, &face, swap_key_of);
        let rows = faces.rows();
        div()
            .look(
                Look::new()
                    .surface_raised()
                    .overflow_hidden()
                    .rounded(theme().radius_xl),
            )
            .child(AnimatedSize::new().children(rows.into_iter().map(|row| {
                FaceRow::new(row.presence)
                    .key(row.key.clone())
                    .content(face_content_of(
                        row.item,
                        scope,
                        pressed,
                        change_scope.clone(),
                        allow.clone(),
                        deny.clone(),
                    ))
            })))
    }
}

const CODER: PermissionAgent = PermissionAgent {
    name: "Coder",
    series: SeriesSlot::Five,
};

fn request_of(id: &str, title: &str, risk: RiskLevel, command: &str) -> ApprovalRequest {
    ApprovalRequest {
        id: id.to_string(),
        title: title.to_string(),
        risk,
        status: ApprovalStatus::Pending,
        command: Some(command.to_string()),
        ..ApprovalRequest::default()
    }
}

fn requests() -> Vec<PermissionEntry> {
    vec![
        PermissionEntry {
            request: request_of(
                "diff",
                "See which files changed since the last commit",
                RiskLevel::Low,
                "git diff --stat",
            ),
            agent: CODER,
            tool: "shell",
            why: "It only reads the repository. Nothing is written or sent.",
        },
        PermissionEntry {
            request: request_of(
                "install",
                "Add a CSV parser to the project",
                RiskLevel::Medium,
                "npm install csv-parse@5.6.0",
            ),
            agent: CODER,
            tool: "shell",
            why: "It downloads code from the npm registry and changes package.json and the lockfile.",
        },
        PermissionEntry {
            request: request_of(
                "cache",
                "Clear the cache of old price pages",
                RiskLevel::High,
                "rm -rf ./tmp/cache",
            ),
            agent: CODER,
            tool: "shell",
            why: "It deletes 214 files that are not in git. They cannot be brought back.",
        },
    ]
}

const NEXT_REQUEST_MS: u64 = 1800;

const DECIDE_AFTER_MS: u64 = 2200;

const PRESS_LEAD: f64 = PRESS_LEAD_MS as f64;

fn announcement_of(entry: &PermissionEntry, result: Option<PermissionResult>) -> String {
    let command = command_of(entry);
    let Some(result) = result else {
        return format!("{} asks to run {command}", entry.agent.name);
    };
    let line = result_line_of(result.decision, result.scope, entry.agent.name);
    format!("{command}: {line}")
}

pub struct Review02 {
    key: Key,
}

component!(Review02);
ndekoui_gpui::default_new!(Review02);

#[allow(dead_code)]
impl Review02 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for Review02 {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let entries = use_hook(window, cx, requests);
        let count = entries.len();
        let last = count - 1;
        let index = use_signal(window, cx, || 0_usize);
        let result = use_signal(window, cx, || None::<PermissionResult>);
        let timeouts = use_timeouts(window, cx);
        let (pressed, press) = use_press::<PermissionPress>(window, cx);
        let card = use_permission_request_handle(window, cx);
        let entry = entries[index()].clone();
        let decide = {
            let index = index.clone();
            let last = last.clone();
            let result = result.clone();
            let timeouts = timeouts.clone();
            move |decided: PermissionResult| {
                let is_decided = result.peek().is_some();
                if is_decided {
                    return;
                }
                result.set(Some(decided));
                let is_last = *index.peek() == last;
                if is_last {
                    return;
                }
                let next = {
                    let index = index.clone();
                    let result = result.clone();
                    move || {
                        result.set(None);
                        *index.write() += 1;
                    }
                };
                timeouts.schedule(next, NEXT_REQUEST_MS);
            }
        };
        let start_over = {
            let index = index.clone();
            let result = result.clone();
            move || {
                timeouts.clear_all();
                result.set(None);
                index.set(0);
            }
        };
        let next_after = (NEXT_REQUEST_MS + DECIDE_AFTER_MS) as f64;
        let steps = vec![
            AutoplayStep::new(1400.0, {
                let card = card.clone();
                move || card.pick_scope(ApprovalScope::Session)
            }),
            AutoplayStep::new(900.0, {
                let card = card.clone();
                move || card.pick_scope(ApprovalScope::Always)
            }),
            AutoplayStep::new(1800.0, {
                let card = card.clone();
                move || card.pick_scope(ApprovalScope::Session)
            }),
            AutoplayStep::new(800.0, {
                let press = press.clone();
                move || press.call(PermissionPress::Allow)
            }),
            AutoplayStep::new(PRESS_LEAD, {
                let card = card.clone();
                move || card.allow()
            }),
            AutoplayStep::new(next_after, {
                let press = press.clone();
                move || press.call(PermissionPress::Allow)
            }),
            AutoplayStep::new(PRESS_LEAD, {
                let card = card.clone();
                move || card.allow()
            }),
            AutoplayStep::new(next_after, move || press.call(PermissionPress::Deny)),
            AutoplayStep::new(PRESS_LEAD, {
                let card = card.clone();
                move || card.deny()
            }),
            AutoplayStep::new(1600.0, hold),
        ];
        let options = AutoplayOptions::new()
            .loop_after(2600.0)
            .on_reset(start_over);
        let demo = use_autoplay(window, cx, steps, options);
        let kept = use_kept_height(window, cx);
        let is_last = index() == last;
        let is_decided = result().is_some();
        let is_finished = is_last && is_decided;
        let is_autoplaying = demo.is_autoplaying();
        let can_start_over = is_finished && !is_autoplaying;
        let position = index() + 1;
        let step_label = format!("Request {position} of {count}");
        let message = announcement_of(&entry, result());
        let announcement = spoken_unless(is_autoplaying, &message).to_string();
        div()
            .look(cn([
                Look::new()
                    .flex()
                    .min_h(rems(27.0))
                    .w_full()
                    .max_w(rems(26.0))
                    .flex_col()
                    .gap_2(),
                Look::new().min_h(kept.min_height()),
            ]))
            .child(
                ClockGate::new().is_active(demo.is_in_view()).child(
                    PermissionRequestCard::new(entry, card)
                        .when_some(result(), |parent, result| parent.result(result))
                        .on_decide(decide)
                        .when_some(pressed(), |parent, pressed| parent.pressed(pressed)),
                ),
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
                            .px_1(),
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
                            .child(step_label),
                    )
                    .when(can_start_over, |parent| {
                        parent.child(
                            Button::new()
                                .look(Look::new().text_color(theme().muted_foreground))
                                .r#type("button")
                                .variant(ButtonVariant::Ghost)
                                .size(ButtonSize::Sm)
                                .on_click(move |_| start_over())
                                .child(RotateCcwIcon::new())
                                .child("Start over"),
                        )
                    }),
            )
            .child(LiveRegion::new().message(announcement))
            .child(demo.probe())
            .child(kept.probe())
    }
}
