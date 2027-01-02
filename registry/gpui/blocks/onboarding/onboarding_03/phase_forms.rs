use gpui::{KeyDownEvent, Role};
use ndekoui_gpui::control::prevent_default;
use ndekoui_gpui::drawing::{RenderRoots, Roots, roots};
use ndekoui_gpui::html;
use ndekoui_gpui::html::WebKey;
use ndekoui_gpui::icons::{MailIcon, PlugIcon, XIcon};
use ndekoui_gpui::prelude::*;

use crate::components::lib::agent_run::series_color_of;
use crate::components::lib::demonstration::pressed_quiet_of;
use crate::components::ui::brand_tile::{BrandTile, BrandTileSize};
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::components::ui::field::{ErrorMatch, Field, FieldDescription, FieldError, FieldLabel};
use crate::components::ui::input::Input;
use crate::components::ui::label::{Label, label_recipe};
use crate::components::ui::mesh_tile::{MeshTile, MeshTileSize};
use crate::components::ui::morph_button::{MorphButton, MorphLabels, MorphState};
use crate::components::ui::radio_group::{RadioGroup, RadioGroupItem};

use super::data::{AGENT_SEED, AGENT_SERIES, JOB_MAX_LENGTH, MODELS, ModelId, TOOLS, Tool, ToolId};
use super::invites::ends_an_address;
use super::session::{ConnectStatus, HintField, TextField, WorkspaceState, status_of};

fn tool_row_look() -> Look {
    Look::new()
        .flex()
        .items_center()
        .gap_3()
        .rounded(theme().radius_lg)
        .p_2p5()
        .transition(Moves::COLORS, 200, Curve::Default)
}

fn model_choice_look() -> Look {
    Look::new()
        .bg(theme().foreground.opacity(0.04))
        .relative()
        .flex()
        .items_center()
        .gap_3()
        .rounded(theme().radius_lg)
        .p_3()
        .transition(Moves::COLORS, 150, Curve::Default)
        .has_data("checked", |look| look.bg(theme().primary.opacity(0.08)))
}

fn invited_look() -> Look {
    Look::new()
        .hairline_border()
        .border_color(theme().foreground.opacity(0.25))
        .flex()
        .h_7()
        .max_w_full()
        .items_center()
        .gap_1p5()
        .rounded_full()
        .border_dashed()
        .pl_2p5()
        .pr_0p5()
        .text_xs()
        .line_height(rems(1.0))
        .transition(Moves::OPACITY, 200, Curve::Default)
        .starting(|look| look.opacity(0.0))
}

fn remove_look() -> Look {
    Look::new()
        .text_color(theme().muted_foreground)
        .flex()
        .size_6()
        .flex_shrink_0()
        .cursor_pointer()
        .items_center()
        .justify_center()
        .rounded_full()
        .transition(Moves::COLORS, 150, Curve::Default)
        .hover(|look| {
            look.bg(theme().foreground.opacity(0.08))
                .text_color(theme().foreground)
        })
        .focus_visible(|look| look.ring(px(3.0), theme().ring.opacity(0.25)))
}

fn lone_hint_look() -> Look {
    Look::new()
        .text_color(theme().destructive_ink)
        .text_xs()
        .line_height(rems(1.0))
        .transition(Moves::OPACITY | Moves::MOVE, 200, Curve::OutStrong)
        .starting(|look| look.translate_y(rems(-0.125)).opacity(0.0))
}

const fn morph_state_of(status: ConnectStatus) -> MorphState {
    match status {
        ConnectStatus::Idle => MorphState::Idle,
        ConnectStatus::Connecting => MorphState::Busy,
        ConnectStatus::Connected => MorphState::Done,
    }
}

fn connect_labels() -> MorphLabels {
    MorphLabels::new("Connect", "Connecting", "Connected")
}

fn hint_for(state: &WorkspaceState, field: HintField) -> Option<String> {
    let hint = state.hint.as_ref()?;
    if hint.field != field {
        return None;
    }
    Some(hint.message.clone())
}

struct RefusedHint {
    key: Key,
    message: Option<String>,
    attempts: u32,
}

roots!(RefusedHint);

impl RefusedHint {
    #[track_caller]
    pub fn new() -> Self {
        Self {
            key: Key::here(),
            message: None,
            attempts: 0,
        }
    }

    pub fn message(mut self, message: impl Into<String>) -> Self {
        self.message = Some(message.into());
        self
    }

    pub fn attempts(mut self, attempts: u32) -> Self {
        self.attempts = attempts;
        self
    }
}

impl RenderRoots for RefusedHint {
    fn render_roots(self, _: &mut Window, _: &mut App) -> Roots {
        let Self {
            message, attempts, ..
        } = self;

        let Some(message) = message else {
            return Roots::new();
        };
        Roots::new().children([attempts].into_iter().map(|attempt| {
            FieldError::new()
                .key(attempt.to_string())
                .matching(ErrorMatch::Always)
                .child(message.clone())
        }))
    }
}

fn tool_tone_of(is_connected: bool) -> Look {
    if is_connected {
        return Look::new().bg(theme().success.opacity(0.08));
    }
    Look::new().bg(theme().foreground.opacity(0.04))
}

fn connect_label_of(status: ConnectStatus, name: &str) -> String {
    match status {
        ConnectStatus::Idle => format!("Connect {name}"),
        ConnectStatus::Connecting => format!("Connecting {name}"),
        ConnectStatus::Connected => format!("{name} connected"),
    }
}

fn field_mark_of(is_first: bool) -> Option<&'static str> {
    if is_first {
        return Some("tools");
    }
    None
}

fn tool_row(
    tool: &'static Tool,
    is_first: bool,
    status: ConnectStatus,
    _shown_hint_id: Option<String>,
    pressed: Option<&'static str>,
    on_connect: EventHandler<ToolId>,
    on_disconnect: EventHandler<ToolId>,
) -> AnyElement {
    let id = tool.id;
    let is_connected = status == ConnectStatus::Connected;
    let row_look = cn([tool_row_look(), tool_tone_of(is_connected)]);
    let label = connect_label_of(status, tool.name);
    let press = format!("connect-{id}");
    let is_pressed = pressed == Some(press.as_str());
    let connect_look = pressed_quiet_of(is_pressed);
    div()
        .id(id)
        .look(row_look)
        .child(BrandTile::new().brand(tool.brand).size(BrandTileSize::Lg))
        .child(
            div()
                .look(Look::new().flex().min_w_0().flex_1().flex_col())
                .child(
                    div()
                        .look(
                            Look::new()
                                .truncate()
                                .text_size(px(13.0))
                                .font_weight(FontWeight::MEDIUM),
                        )
                        .child(tool.name),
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
                        .child(tool.shares),
                ),
        )
        .child(
            MorphButton::new()
                .look(connect_look)
                .r#type("button")
                .size(ButtonSize::Sm)
                .variant(ButtonVariant::Outline)
                .data("connect", true)
                .data(format!("connect={id}"), true)
                .data("field", field_mark_of(is_first).is_some())
                .aria_label(label)
                .state(morph_state_of(status))
                .labels(connect_labels())
                .idle_icon(move || PlugIcon::new().into_any_element())
                .on_click({
                    let id = id;
                    move |_| on_connect.call(id)
                }),
        )
        .child(
            div()
                .look(
                    Look::new()
                        .flex()
                        .size_7()
                        .flex_shrink_0()
                        .items_center()
                        .justify_center(),
                )
                .when(is_connected, |parent| {
                    parent.child(
                        Button::new()
                            .look(
                                Look::new()
                                    .text_color(theme().muted_foreground)
                                    .transition(
                                        Moves::OPACITY | Moves::COLORS | Moves::MOVE,
                                        200,
                                        Curve::Default,
                                    )
                                    .starting(|look| look.opacity(0.0)),
                            )
                            .r#type("button")
                            .variant(ButtonVariant::Ghost)
                            .size(ButtonSize::IconSm)
                            .aria_label(format!("Disconnect {}", tool.name))
                            .on_click(move |_| on_disconnect.call(id))
                            .child(XIcon::new()),
                    )
                }),
        )
        .into_any_element()
}

pub struct ToolsStep {
    key: Key,
    state: WorkspaceState,
    pressed: Option<&'static str>,
    on_connect: EventHandler<ToolId>,
    on_disconnect: EventHandler<ToolId>,
}

component!(ToolsStep);

#[allow(dead_code)]
impl ToolsStep {
    #[track_caller]
    pub fn new(state: WorkspaceState) -> Self {
        Self {
            key: Key::here(),
            state,
            pressed: None,
            on_connect: Callback::new(|_| {}),
            on_disconnect: Callback::new(|_| {}),
        }
    }

    pub fn pressed(mut self, pressed: &'static str) -> Self {
        self.pressed = Some(pressed);
        self
    }

    pub fn on_connect(mut self, on_connect: impl Fn(ToolId) + 'static) -> Self {
        self.on_connect = Callback::new(on_connect);
        self
    }

    pub fn on_disconnect(mut self, on_disconnect: impl Fn(ToolId) + 'static) -> Self {
        self.on_disconnect = Callback::new(on_disconnect);
        self
    }
}

impl RenderOnce for ToolsStep {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            state,
            pressed,
            on_connect,
            on_disconnect,
            ..
        } = self;

        let hint_id = use_id(window, cx);
        let tools_hint = hint_for(&state, HintField::Tools);
        let is_hint_shown = tools_hint.is_some();
        let shown_hint_id = is_hint_shown.then(|| hint_id.clone());
        let mut rows = Vec::new();
        for (index, tool) in TOOLS.iter().enumerate() {
            let is_first = index == 0;
            let status = status_of(&state, tool.id);
            let row = tool_row(
                tool,
                is_first,
                status,
                shown_hint_id.clone(),
                pressed,
                on_connect.clone(),
                on_disconnect.clone(),
            );
            rows.push(row);
        }
        div()
            .look(Look::new().flex().flex_col().gap_2())
            .child(
                div()
                    .look(Look::new().flex().flex_col().gap_1p5())
                    .role(Role::List)
                    .aria_label("Tools")
                    .children(rows.into_iter()),
            )
            .when_some(tools_hint, |parent, message| {
                parent.children([state.attempts].into_iter().map(|attempt| {
                    div()
                        .id(attempt.to_string())
                        .look(lone_hint_look())
                        .child(message.clone())
                }))
            })
    }
}

fn is_box_empty_of(state: &WorkspaceState) -> bool {
    let draft = state.invite_draft.trim();
    draft.is_empty()
}

fn invited_chip(address: &str, on_remove: EventHandler<String>) -> AnyElement {
    let removed = address.to_string();
    div()
        .id(address.to_string())
        .look(invited_look())
        .child(
            MailIcon::new().look(
                Look::new()
                    .text_color(theme().muted_foreground)
                    .size_3p5()
                    .flex_shrink_0(),
            ),
        )
        .child(
            div()
                .look(Look::new().min_w_0().truncate())
                .child(address.to_string()),
        )
        .child(
            html::button()
                .look(remove_look())
                .aria_label(format!("Remove {address}"))
                .on_click(move |_| on_remove.call(removed.clone()))
                .child(XIcon::new().look(Look::new().size_3p5())),
        )
        .into_any_element()
}

pub struct TeamStep {
    key: Key,
    state: WorkspaceState,
    pressed: Option<&'static str>,
    on_type: EventHandler<(TextField, String)>,
    on_commit: EventHandler<()>,
    on_remove: EventHandler<String>,
}

component!(TeamStep);

#[allow(dead_code)]
impl TeamStep {
    #[track_caller]
    pub fn new(state: WorkspaceState) -> Self {
        Self {
            key: Key::here(),
            state,
            pressed: None,
            on_type: Callback::new(|_| {}),
            on_commit: Callback::new(|_| {}),
            on_remove: Callback::new(|_| {}),
        }
    }

    pub fn pressed(mut self, pressed: &'static str) -> Self {
        self.pressed = Some(pressed);
        self
    }

    pub fn on_type(mut self, on_type: impl Fn((TextField, String)) + 'static) -> Self {
        self.on_type = Callback::new(on_type);
        self
    }

    pub fn on_commit(mut self, on_commit: impl Fn(()) + 'static) -> Self {
        self.on_commit = Callback::new(on_commit);
        self
    }

    pub fn on_remove(mut self, on_remove: impl Fn(String) + 'static) -> Self {
        self.on_remove = Callback::new(on_remove);
        self
    }
}

impl RenderOnce for TeamStep {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            state,
            pressed,
            on_type,
            on_commit,
            on_remove,
            ..
        } = self;

        let invites_hint = hint_for(&state, HintField::Invites);
        let has_invites_hint = invites_hint.is_some();
        let has_invites = !state.invites.is_empty();
        let is_box_empty = is_box_empty_of(&state);
        let is_add_pressed = pressed == Some("add-invite");
        let add_look = cn([
            Look::new().flex_shrink_0(),
            pressed_quiet_of(is_add_pressed),
        ]);
        let draft = state.invite_draft.clone();
        let type_address = {
            let on_commit = on_commit.clone();
            move |value: String| {
                let is_ended = ends_an_address(&value);
                on_type.call((TextField::InviteDraft, value));
                if is_ended {
                    on_commit.call(());
                }
            }
        };
        let add_on_enter = {
            let on_commit = on_commit.clone();
            move |event: KeyDownEvent| {
                let is_enter = html::key_of(&event) == WebKey::Enter;
                if !is_enter || is_box_empty {
                    return;
                }
                prevent_default();
                on_commit.call(());
            }
        };
        let mut chips = Vec::new();
        for address in &state.invites {
            chips.push(invited_chip(address, on_remove.clone()));
        }
        div()
            .look(Look::new().flex().flex_col().gap_3())
            .child(
                Field::new()
                    .invalid(has_invites_hint)
                    .child(FieldLabel::new().child("Email addresses"))
                    .child(
                        div()
                            .look(Look::new().flex().items_center().gap_2())
                            .child(
                                Input::new()
                                    .data("field", true)
                                    .data("field=invites", true)
                                    .placeholder("name@company.com")
                                    .value(draft)
                                    .on_value_change(type_address)
                                    .on_key_down(add_on_enter),
                            )
                            .child(
                                Button::new()
                                    .look(add_look)
                                    .r#type("button")
                                    .variant(ButtonVariant::Outline)
                                    .on_click(move |_| on_commit.call(()))
                                    .child("Add"),
                            ),
                    )
                    .children(
                        RefusedHint::new()
                            .when_some(invites_hint, |parent, message| parent.message(message))
                            .attempts(state.attempts)
                            .roots(window, cx),
                    )
                    .when(!has_invites_hint, |parent| {
                        parent.child(
                            FieldDescription::new()
                                .child("Press Enter after each address, or paste several at once"),
                        )
                    }),
            )
            .child(
                div()
                    .look(Look::new().flex().min_h_7().items_center())
                    .map(|parent| {
                        if has_invites {
                            return parent.child(
                                div()
                                    .look(Look::new().flex().min_w_0().flex_wrap().gap_1p5())
                                    .role(Role::List)
                                    .aria_label("People to invite")
                                    .children(chips.into_iter()),
                            );
                        }
                        parent.child(
                            div()
                                .look(
                                    Look::new()
                                        .text_color(theme().muted_foreground)
                                        .text_xs()
                                        .line_height(rems(1.0)),
                                )
                                .child("Nobody is invited yet"),
                        )
                    }),
            )
    }
}

pub struct AgentStep {
    key: Key,
    state: WorkspaceState,
    on_type: EventHandler<(TextField, String)>,
    on_pick_model: EventHandler<ModelId>,
}

component!(AgentStep);

#[allow(dead_code)]
impl AgentStep {
    #[track_caller]
    pub fn new(state: WorkspaceState) -> Self {
        Self {
            key: Key::here(),
            state,
            on_type: Callback::new(|_| {}),
            on_pick_model: Callback::new(|_| {}),
        }
    }

    pub fn on_type(mut self, on_type: impl Fn((TextField, String)) + 'static) -> Self {
        self.on_type = Callback::new(on_type);
        self
    }

    pub fn on_pick_model(mut self, on_pick_model: impl Fn(ModelId) + 'static) -> Self {
        self.on_pick_model = Callback::new(on_pick_model);
        self
    }
}

impl RenderOnce for AgentStep {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            state,
            on_type,
            on_pick_model,
            ..
        } = self;

        let models_id = use_id(window, cx);
        let name_hint = hint_for(&state, HintField::AgentName);
        let job_hint = hint_for(&state, HintField::Job);
        let has_name_hint = name_hint.is_some();
        let has_job_hint = job_hint.is_some();
        let agent_name = state.agent_name.clone();
        let job = state.job.clone();
        let picked = state.model.to_string();
        let type_name = {
            let on_type = on_type.clone();
            move |value: String| on_type.call((TextField::AgentName, value))
        };
        let type_job = move |value: String| on_type.call((TextField::Job, value));
        let pick = move |value: String| {
            let model = MODELS.iter().find(|candidate| candidate.id == value);
            if let Some(model) = model {
                on_pick_model.call(model.id);
            }
        };
        div()
            .look(Look::new().flex().flex_col().gap_4())
            .child(
                Field::new()
                    .invalid(has_name_hint)
                    .child(FieldLabel::new().child("Name"))
                    .child(
                        div()
                            .look(Look::new().flex().items_center().gap_2())
                            .child(
                                MeshTile::new()
                                    .seed(AGENT_SEED)
                                    .color(series_color_of(AGENT_SERIES))
                                    .size(MeshTileSize::Lg),
                            )
                            .child(
                                Input::new()
                                    .data("field", true)
                                    .data("field=agentName", true)
                                    .placeholder("What your team will call it")
                                    .value(agent_name)
                                    .on_value_change(type_name),
                            ),
                    )
                    .children(
                        RefusedHint::new()
                            .when_some(name_hint, |parent, message| parent.message(message))
                            .attempts(state.attempts)
                            .roots(window, cx),
                    ),
            )
            .child(
                div()
                    .look(Look::new().flex().flex_col().gap_1p5())
                    .child(div().look(label_recipe()).child("Model"))
                    .child(
                        RadioGroup::new()
                            .look(
                                Look::new()
                                    .grid_cols(1)
                                    .gap_2()
                                    .at_container(px(448.0), |look| look.grid_cols(3)),
                            )
                            .value(picked)
                            .on_value_change(pick)
                            .children(MODELS.iter().map(|model| {
                                div()
                                    .id(model.id)
                                    .look(model_choice_look())
                                    .child(
                                        RadioGroupItem::new()
                                            .look(Look::new().order(1).after(|look| {
                                                look.absolute().inset_0().rounded(theme().radius_lg)
                                            }))
                                            .id(format!("{models_id}-{}", model.id))
                                            .value(model.id),
                                    )
                                    .child(
                                        BrandTile::new().brand(model.brand).size(BrandTileSize::Lg),
                                    )
                                    .child(
                                        div()
                                            .look(
                                                Look::new()
                                                    .flex()
                                                    .min_w_0()
                                                    .flex_1()
                                                    .flex_col()
                                                    .gap_1(),
                                            )
                                            .child(
                                                Label::new()
                                                    .r#for(format!("{models_id}-{}", model.id))
                                                    .child(model.name),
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
                                                    .child(model.maker),
                                            ),
                                    )
                            })),
                    ),
            )
            .child(
                Field::new()
                    .invalid(has_job_hint)
                    .child(FieldLabel::new().child("Its job"))
                    .child(
                        Input::new()
                            .data("field", true)
                            .data("field=job", true)
                            .maxlength(JOB_MAX_LENGTH)
                            .placeholder("One sentence, the way you would ask a teammate")
                            .value(job)
                            .on_value_change(type_job),
                    )
                    .children(
                        RefusedHint::new()
                            .when_some(job_hint, |parent, message| parent.message(message))
                            .attempts(state.attempts)
                            .roots(window, cx),
                    )
                    .when(!has_job_hint, |parent| {
                        parent.child(
                            FieldDescription::new()
                                .child("It runs once with your tools as soon as it is created"),
                        )
                    }),
            )
    }
}
