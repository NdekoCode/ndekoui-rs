use gpui::KeyDownEvent;
use ndekoui_gpui::control::prevent_default;
use ndekoui_gpui::drawing::Roots;
use ndekoui_gpui::icons::{CheckIcon, CopyIcon, TriangleAlertIcon};
use ndekoui_gpui::motion::{PresenceMode, PresenceRow, use_presence_list, use_row_presence};
use ndekoui_gpui::prelude::*;
use ndekoui_gpui::text_field::FormEvent;
use ndekoui_gpui::{control, html};

use crate::components::lib::demonstration::{pressed_quiet_of, pressed_solid_of};
use crate::components::lib::motion_presets::fade_presence;
use crate::components::ui::animated_size::{AnimatedSize, AnimatedSizeAs, SizeAxis};
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::components::ui::chat_motion::Swap;
use crate::components::ui::input::Input;
use crate::components::ui::label::Label;
use crate::components::ui::morph_button::{MorphButton, MorphLabels, MorphState};
use crate::components::ui::segments::{Segment, Segments};
use crate::components::ui::wash::Wash;

use super::data::{Access, Environment, NAME_MAX_LENGTH};
use super::session::{CreateStatus, KeysAction, KeysState, Secret};
use super::settings_frame::ErrorLine;

const ENVIRONMENTS: [Environment; 2] = [Environment::Live, Environment::Test];

const ACCESSES: [Access; 2] = [Access::Full, Access::Read];

#[derive(Clone, PartialEq)]
enum SlotContent {
    Form(KeysState),
    Secret(Secret),
}

fn key_of_content(content: &SlotContent) -> &'static str {
    match content {
        SlotContent::Form(_) => "form",
        SlotContent::Secret(_) => "secret",
    }
}

fn environment_segments() -> Vec<Segment> {
    ENVIRONMENTS
        .iter()
        .map(|environment| Segment::new(environment.value(), environment.label()))
        .collect()
}

fn access_segments() -> Vec<Segment> {
    ACCESSES
        .iter()
        .map(|access| Segment::new(access.value(), access.label()))
        .collect()
}

fn environment_from(value: &str) -> Option<Environment> {
    let found = ENVIRONMENTS
        .iter()
        .find(|environment| environment.value() == value);
    found.copied()
}

fn access_from(value: &str) -> Option<Access> {
    let found = ACCESSES.iter().find(|access| access.value() == value);
    found.copied()
}

fn environment_line_of(environment: Environment) -> &'static str {
    match environment {
        Environment::Live => "Reaches your real data and is billed",
        Environment::Test => "Reaches a sandbox and costs nothing",
    }
}

fn create_labels() -> MorphLabels {
    MorphLabels::new("Create key", "Creating", "Created")
}

fn morph_of(status: CreateStatus) -> MorphState {
    if status == CreateStatus::Creating {
        return MorphState::Busy;
    }
    MorphState::Idle
}

fn is_form_status(status: CreateStatus) -> bool {
    let is_editing = status == CreateStatus::Editing;
    let is_creating = status == CreateStatus::Creating;
    is_editing || is_creating
}

fn shown_secret_of(state: &KeysState) -> Option<Secret> {
    if state.status != CreateStatus::Revealed {
        return None;
    }
    state.secret.clone()
}

fn copy_label_of(is_copied: bool) -> &'static str {
    if is_copied {
        return "Copied";
    }
    "Copy key"
}

struct KeyForm {
    key: Key,
    state: KeysState,
    pressed: Option<&'static str>,
    on_action: EventHandler<KeysAction>,
    on_submit: EventHandler<()>,
    on_close: EventHandler<()>,
}

component!(KeyForm);

impl KeyForm {
    #[track_caller]
    pub fn new(state: KeysState) -> Self {
        Self {
            key: Key::here(),
            state,
            pressed: None,
            on_action: Callback::new(|_| {}),
            on_submit: Callback::new(|_| {}),
            on_close: Callback::new(|_| {}),
        }
    }

    pub fn pressed(mut self, pressed: Option<&'static str>) -> Self {
        self.pressed = pressed;
        self
    }

    pub fn on_action(mut self, on_action: impl Fn(KeysAction) + 'static) -> Self {
        self.on_action = Callback::new(on_action);
        self
    }

    pub fn on_submit(mut self, on_submit: impl Fn(()) + 'static) -> Self {
        self.on_submit = Callback::new(on_submit);
        self
    }

    pub fn on_close(mut self, on_close: impl Fn(()) + 'static) -> Self {
        self.on_close = Callback::new(on_close);
        self
    }
}

impl RenderOnce for KeyForm {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            state,
            pressed,
            on_action,
            on_submit,
            on_close,
            ..
        } = self;

        let name_id = use_id(window, cx);
        let label_for = name_id.clone();
        let error_id = use_id(window, cx);
        let draft = &state.draft;
        let is_creating = state.status == CreateStatus::Creating;
        let has_error = state.name_error.is_some();
        let environment_value = draft.environment.value();
        let access_value = draft.access.value();
        let environment_line = environment_line_of(draft.environment);
        let max_length = NAME_MAX_LENGTH.to_string();
        let is_submit_pressed = pressed == Some("submit");
        let submit_look = pressed_solid_of(is_submit_pressed);
        let pick_environment = {
            let on_action = on_action.clone();
            move |value: String| {
                let Some(environment) = environment_from(&value) else {
                    return;
                };
                on_action.call(KeysAction::EnvironmentPicked { environment });
            }
        };
        let pick_access = {
            let on_action = on_action.clone();
            move |value: String| {
                let Some(access) = access_from(&value) else {
                    return;
                };
                on_action.call(KeysAction::AccessPicked { access });
            }
        };
        let submit = move |_: FormEvent| {
            prevent_default();
            on_submit.call(());
        };
        let close_on_escape = {
            let on_close = on_close.clone();
            move |event: KeyDownEvent| {
                let key = html::key_of(&event).to_string();
                if key != "Escape" {
                    return;
                }
                prevent_default();
                on_close.call(());
            }
        };
        control::form(
            submit,
            html::tag()
                .look(
                    Look::new()
                        .bg(theme().foreground.opacity(0.025))
                        .flex()
                        .flex_col()
                        .gap_4()
                        .p_4(),
                )
                .on_key_down(close_on_escape)
                .child(
                    div()
                        .look(Look::new().flex().flex_col().gap_1p5())
                        .child(Label::new().r#for(label_for).child("Name"))
                        .child(
                            Input::new()
                                .look(Look::new().at_container(px(512.0), |look| look.max_w_80()))
                                .id(name_id)
                                .data("key-name", true)
                                .maxlength(max_length)
                                .placeholder("Where the key is used")
                                .readonly(is_creating)
                                .aria_invalid(has_error)
                                .value(draft.name.clone())
                                .on_value_change(move |value: String| {
                                    on_action.call(KeysAction::Named { value })
                                }),
                        )
                        .child(
                            ErrorLine::new()
                                .id(error_id)
                                .when_some(state.name_error.clone(), |parent, error| {
                                    parent.error(error)
                                })
                                .attempts(state.attempts),
                        ),
                )
                .child(
                    div()
                        .look(Look::new().flex().flex_wrap().gap_x_8().gap_y_4())
                        .child(
                            div()
                                .look(Look::new().flex().flex_col().gap_1p5())
                                .child(
                                    div()
                                        .look(
                                            Look::new()
                                                .text_size(px(13.0))
                                                .line_height(relative(1.0))
                                                .font_weight(FontWeight::MEDIUM),
                                        )
                                        .child("Environment"),
                                )
                                .child(
                                    Segments::new()
                                        .look(Look::new().w_fit())
                                        .value(environment_value)
                                        .segments(environment_segments())
                                        .label("Environment")
                                        .on_value_change(pick_environment),
                                )
                                .child(
                                    div()
                                        .look(
                                            Look::new()
                                                .text_color(theme().muted_foreground)
                                                .flex()
                                                .text_xs()
                                                .line_height(rems(1.0)),
                                        )
                                        .child(
                                            Swap::new()
                                                .swap_key(environment_value)
                                                .content(move || environment_line),
                                        ),
                                ),
                        )
                        .child(
                            div()
                                .look(Look::new().flex().flex_col().gap_1p5())
                                .child(
                                    div()
                                        .look(
                                            Look::new()
                                                .text_size(px(13.0))
                                                .line_height(relative(1.0))
                                                .font_weight(FontWeight::MEDIUM),
                                        )
                                        .child("Access"),
                                )
                                .child(
                                    Segments::new()
                                        .look(Look::new().w_fit())
                                        .value(access_value)
                                        .segments(access_segments())
                                        .label("Access")
                                        .on_value_change(pick_access),
                                ),
                        ),
                )
                .child(
                    div()
                        .look(
                            Look::new()
                                .flex()
                                .flex_wrap()
                                .items_center()
                                .justify_end()
                                .gap_2(),
                        )
                        .child(
                            Button::new()
                                .r#type("button")
                                .variant(ButtonVariant::Ghost)
                                .disabled(is_creating)
                                .on_click(move |_| on_close.call(()))
                                .child("Cancel"),
                        )
                        .child(
                            MorphButton::new()
                                .look(submit_look)
                                .r#type("submit")
                                .state(morph_of(state.status))
                                .labels(create_labels()),
                        ),
                ),
        )
    }
}

struct SecretPanel {
    key: Key,
    secret: Secret,
    pressed: Option<&'static str>,
    on_copy: EventHandler<()>,
    on_hide: EventHandler<()>,
}

component!(SecretPanel);

impl SecretPanel {
    #[track_caller]
    pub fn new(secret: Secret) -> Self {
        Self {
            key: Key::here(),
            secret,
            pressed: None,
            on_copy: Callback::new(|_| {}),
            on_hide: Callback::new(|_| {}),
        }
    }

    pub fn pressed(mut self, pressed: Option<&'static str>) -> Self {
        self.pressed = pressed;
        self
    }

    pub fn on_copy(mut self, on_copy: impl Fn(()) + 'static) -> Self {
        self.on_copy = Callback::new(on_copy);
        self
    }

    pub fn on_hide(mut self, on_hide: impl Fn(()) + 'static) -> Self {
        self.on_hide = Callback::new(on_hide);
        self
    }
}

impl RenderOnce for SecretPanel {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self {
            secret,
            pressed,
            on_copy,
            on_hide,
            ..
        } = self;

        let is_copied = secret.is_copied;
        let copied_key = is_copied.to_string();
        let copy_label = copy_label_of(is_copied);
        let heading = format!("Copy the key for {} now.", secret.name);
        let is_copy_pressed = pressed == Some("copy");
        let copy_look = pressed_solid_of(is_copy_pressed);
        let is_hide_pressed = pressed == Some("hide");
        let hide_look = pressed_quiet_of(is_hide_pressed);
        div()
            .look(Look::new().relative().flex().flex_col().gap_3().p_4())
            .child(Wash::new().color(theme().warning))
            .child(
                div()
                    .look(Look::new().flex().items_start().gap_2().text_size(px(13.0)))
                    .child(
                        TriangleAlertIcon::new()
                            .look(
                                Look::new()
                                    .text_color(theme().warning_foreground)
                                    .mt_0p5()
                                    .size_4()
                                    .flex_shrink_0(),
                            ),
                    )
                    .child(
                        html::inline()
                            .child(
                                div()
                                    .look(Look::new().font_weight(FontWeight::MEDIUM))
                                    .child(heading),
                            )
                            .child(
                                " It is shown once: after you hide it, only its last four characters stay.",
                            ),
                    ),
            )
            .child(
                div()
                    .look(
                        Look::new()
                            .bg(theme().foreground.opacity(0.05))
                            .flex()
                            .flex_wrap()
                            .items_center()
                            .gap_2()
                            .rounded(theme().radius_lg)
                            .p_1p5()
                            .pl_3(),
                    )
                    .child(
                        div()
                            .look(
                                cn([
                                    Look::new().font_family(MONO),
                                    Look::new()
                                        .min_w_0()
                                        .flex_1()
                                        .flex_basis(rems(12.0))
                                        .font_family(MONO)
                                        .text_size(px(13.0)),
                                ]),
                            )
                            .child(secret.value.clone()),
                    )
                    .child(
                        Button::new()
                            .look(copy_look)
                            .r#type("button")
                            .size(ButtonSize::Sm)
                            .data("secret-copy", true)
                            .on_click(move |_| on_copy.call(()))
                            .child(
                                Swap::new()
                                    .swap_key(copied_key)
                                    .content(move || {
                                        Roots::new()
                                            .when(is_copied, |parent| parent.child(CheckIcon::new()))
                                            .when(!is_copied, |parent| parent.child(CopyIcon::new()))
                                    }),
                            )
                            .child(
                                AnimatedSize::new()
                                    .r#as(AnimatedSizeAs::Span)
                                    .axis(SizeAxis::Width)
                                    .content_look(Look::new().relative().flex())
                                    .child(
                                        Swap::new().swap_key(copy_label).content(move || copy_label),
                                    ),
                            ),
                    ),
            )
            .child(
                div()
                    .look(
                        Look::new()
                            .flex()
                            .flex_wrap()
                            .items_center()
                            .justify_between()
                            .gap_x_4()
                            .gap_y_2(),
                    )
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .text_color(theme().muted_foreground)
                                    .text_xs()
                                    .line_height(rems(1.0)),
                            )
                            .child("A sample key: it opens nothing in this preview"),
                    )
                    .child(
                        Button::new()
                            .look(hide_look)
                            .r#type("button")
                            .variant(ButtonVariant::Outline)
                            .size(ButtonSize::Sm)
                            .on_click(move |_| on_hide.call(()))
                            .child("Hide key"),
                    ),
            )
    }
}

struct SlotRow {
    key: Key,
    presence: PresenceRow,
    children: Vec<AnyElement>,
}

component!(SlotRow);

impl SlotRow {
    #[track_caller]
    pub fn new(presence: PresenceRow) -> Self {
        Self {
            key: Key::here(),
            presence,
            children: Vec::new(),
        }
    }
}

impl ParentElement for SlotRow {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.children.extend(elements);
    }
}

impl RenderOnce for SlotRow {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            presence, children, ..
        } = self;

        let presence = use_row_presence(window, cx, presence, fade_presence());
        div()
            .look(presence.look())
            .children(children)
            .carried(presence)
    }
}

pub struct CreateSlot {
    key: Key,
    state: KeysState,
    pressed: Option<&'static str>,
    on_action: EventHandler<KeysAction>,
    on_submit: EventHandler<()>,
    on_close: EventHandler<()>,
    on_copy: EventHandler<()>,
    on_hide: EventHandler<()>,
}

component!(CreateSlot);

#[allow(dead_code)]
impl CreateSlot {
    #[track_caller]
    pub fn new(state: KeysState) -> Self {
        Self {
            key: Key::here(),
            state,
            pressed: None,
            on_action: Callback::new(|_| {}),
            on_submit: Callback::new(|_| {}),
            on_close: Callback::new(|_| {}),
            on_copy: Callback::new(|_| {}),
            on_hide: Callback::new(|_| {}),
        }
    }

    pub fn pressed(mut self, pressed: Option<&'static str>) -> Self {
        self.pressed = pressed;
        self
    }

    pub fn on_action(mut self, on_action: impl Fn(KeysAction) + 'static) -> Self {
        self.on_action = Callback::new(on_action);
        self
    }

    pub fn on_submit(mut self, on_submit: impl Fn(()) + 'static) -> Self {
        self.on_submit = Callback::new(on_submit);
        self
    }

    pub fn on_close(mut self, on_close: impl Fn(()) + 'static) -> Self {
        self.on_close = Callback::new(on_close);
        self
    }

    pub fn on_copy(mut self, on_copy: impl Fn(()) + 'static) -> Self {
        self.on_copy = Callback::new(on_copy);
        self
    }

    pub fn on_hide(mut self, on_hide: impl Fn(()) + 'static) -> Self {
        self.on_hide = Callback::new(on_hide);
        self
    }
}

impl RenderOnce for CreateSlot {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            state,
            pressed,
            on_action,
            on_submit,
            on_close,
            on_copy,
            on_hide,
            ..
        } = self;

        let is_form = is_form_status(state.status);
        let secret = shown_secret_of(&state);
        let mut contents = Vec::new();
        if is_form {
            contents.push(SlotContent::Form(state));
        }
        if let Some(secret) = secret {
            contents.push(SlotContent::Secret(secret));
        }
        let list = use_presence_list(
            window,
            cx,
            &contents,
            key_of_content,
            PresenceMode::PopLayout,
        );
        let rows = list.rows();
        let content_of = move |content: SlotContent| match content {
            SlotContent::Form(state) => {
                let on_action = on_action.clone();
                let on_submit = on_submit.clone();
                let on_close = on_close.clone();
                KeyForm::new(state)
                    .pressed(pressed)
                    .on_action(move |action| on_action.call(action))
                    .on_submit(move |()| on_submit.call(()))
                    .on_close(move |()| on_close.call(()))
                    .into_any_element()
            }
            SlotContent::Secret(secret) => {
                let on_copy = on_copy.clone();
                let on_hide = on_hide.clone();
                SecretPanel::new(secret)
                    .pressed(pressed)
                    .on_copy(move |()| on_copy.call(()))
                    .on_hide(move |()| on_hide.call(()))
                    .into_any_element()
            }
        };
        AnimatedSize::new()
            .content_look(Look::new().relative())
            .children(rows.into_iter().map(|row| {
                SlotRow::new(row.presence)
                    .key(row.key)
                    .child(content_of(row.item))
            }))
    }
}
