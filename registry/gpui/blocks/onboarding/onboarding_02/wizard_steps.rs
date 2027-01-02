use gpui::{KeyDownEvent, Role};
use ndekoui_gpui::control::prevent_default;
use ndekoui_gpui::drawing::{RenderRoots, Roots, roots};
use ndekoui_gpui::html;
use ndekoui_gpui::html::WebKey;
use ndekoui_gpui::icons::{MailIcon, XIcon};
use ndekoui_gpui::prelude::*;

use crate::components::lib::demonstration::pressed_quiet_of;
use crate::components::ui::brand_tile::{BrandTile, BrandTileSize};
use crate::components::ui::button::{Button, ButtonVariant};
use crate::components::ui::field::{ErrorMatch, Field, FieldDescription, FieldError, FieldLabel};
use crate::components::ui::input::Input;
use crate::components::ui::label::{Label, label_recipe};
use crate::components::ui::radio_group::{RadioGroup, RadioGroupItem};
use crate::components::ui::segments::{Segment, Segments};

use super::data::{Fields, ROLES, RoleName, SOURCES, SourceId, URL_PREFIX};
use super::session::{TextField, WizardAction};
use super::validate::{Errors, FieldName, is_separator};

fn choice_look() -> Look {
    Look::new()
        .bg(theme().foreground.opacity(0.04))
        .relative()
        .flex()
        .items_center()
        .gap_3()
        .rounded(theme().radius_lg)
        .p_3()
        .transition(Moves::COLORS | Moves::MOVE, 150, Curve::Default)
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

fn lone_error_look() -> Look {
    Look::new()
        .text_color(theme().destructive_ink)
        .text_xs()
        .line_height(rems(1.0))
        .transition(Moves::OPACITY | Moves::MOVE, 200, Curve::OutStrong)
        .starting(|look| look.translate_y(rems(-0.125)).opacity(0.0))
}

fn error_of(errors: &Errors, field: FieldName) -> Option<String> {
    let message = errors.get(&field)?;
    Some(message.clone())
}

struct RefusedError {
    key: Key,
    message: Option<String>,
    attempts: u32,
}

roots!(RefusedError);

impl RefusedError {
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

impl RenderRoots for RefusedError {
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

pub struct WorkspaceStep {
    key: Key,
    fields: Fields,
    errors: Errors,
    attempts: u32,
    on_action: EventHandler<WizardAction>,
}

component!(WorkspaceStep);

#[allow(dead_code)]
impl WorkspaceStep {
    #[track_caller]
    pub fn new(fields: Fields) -> Self {
        Self {
            key: Key::here(),
            fields,
            errors: Default::default(),
            attempts: 0,
            on_action: Callback::new(|_| {}),
        }
    }

    pub fn errors(mut self, errors: Errors) -> Self {
        self.errors = errors;
        self
    }

    pub fn attempts(mut self, attempts: u32) -> Self {
        self.attempts = attempts;
        self
    }

    pub fn on_action(mut self, on_action: impl Fn(WizardAction) + 'static) -> Self {
        self.on_action = Callback::new(on_action);
        self
    }
}

impl RenderOnce for WorkspaceStep {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            fields,
            errors,
            attempts,
            on_action,
            ..
        } = self;

        let name_error = error_of(&errors, FieldName::Name);
        let slug_error = error_of(&errors, FieldName::Slug);
        let has_name_error = name_error.is_some();
        let has_slug_error = slug_error.is_some();
        let name = fields.name.clone();
        let slug = fields.slug.clone();
        let type_name = {
            let on_action = on_action.clone();
            move |value: String| {
                on_action.call(WizardAction::Typed(TextField::Name, value));
            }
        };
        let type_slug = move |value: String| {
            on_action.call(WizardAction::Typed(TextField::Slug, value));
        };
        div()
            .look(Look::new().flex().flex_col().gap_4())
            .child(
                Field::new()
                    .invalid(has_name_error)
                    .child(FieldLabel::new().child("Workspace name"))
                    .child(
                        Input::new()
                            .data("field", true)
                            .data("field=name", true)
                            .placeholder("The name of your company or team")
                            .value(name)
                            .on_value_change(type_name),
                    )
                    .children(
                        RefusedError::new()
                            .when_some(name_error, |parent, message| parent.message(message))
                            .attempts(attempts)
                            .roots(window, cx),
                    ),
            )
            .child(
                Field::new()
                    .invalid(has_slug_error)
                    .child(FieldLabel::new().child("Workspace address"))
                    .child(
                        div()
                            .look(Look::new().flex().items_center().gap_2())
                            .child(
                                div()
                                    .look(
                                        Look::new()
                                            .text_color(theme().muted_foreground)
                                            .flex_shrink_0()
                                            .text_size(px(13.0)),
                                    )
                                    .child(URL_PREFIX),
                            )
                            .child(
                                Input::new()
                                    .data("field", true)
                                    .data("field=slug", true)
                                    .placeholder("your-workspace")
                                    .value(slug)
                                    .on_value_change(type_slug),
                            ),
                    )
                    .children(
                        RefusedError::new()
                            .when_some(slug_error, |parent, message| parent.message(message))
                            .attempts(attempts)
                            .roots(window, cx),
                    )
                    .when(!has_slug_error, |parent| {
                        parent.child(
                            FieldDescription::new()
                                .child("It follows the name until you change it"),
                        )
                    }),
            )
    }
}

fn field_mark_of(index: usize) -> Option<&'static str> {
    if index == 0 {
        return Some("source");
    }
    None
}

fn picked_value_of(fields: &Fields) -> String {
    let source = fields.source.unwrap_or_default();
    source.to_string()
}

fn choice_look_of(pressed: Option<&'static str>, id: SourceId) -> Look {
    let press = format!("source-{id}");
    let is_pressed = pressed == Some(press.as_str());
    cn([choice_look(), pressed_quiet_of(is_pressed)])
}

pub struct SourceStep {
    key: Key,
    fields: Fields,
    errors: Errors,
    attempts: u32,
    pressed: Option<&'static str>,
    on_action: EventHandler<WizardAction>,
}

component!(SourceStep);

#[allow(dead_code)]
impl SourceStep {
    #[track_caller]
    pub fn new(fields: Fields) -> Self {
        Self {
            key: Key::here(),
            fields,
            errors: Default::default(),
            attempts: 0,
            pressed: None,
            on_action: Callback::new(|_| {}),
        }
    }

    pub fn errors(mut self, errors: Errors) -> Self {
        self.errors = errors;
        self
    }

    pub fn attempts(mut self, attempts: u32) -> Self {
        self.attempts = attempts;
        self
    }

    pub fn pressed(mut self, pressed: &'static str) -> Self {
        self.pressed = Some(pressed);
        self
    }

    pub fn on_action(mut self, on_action: impl Fn(WizardAction) + 'static) -> Self {
        self.on_action = Callback::new(on_action);
        self
    }
}

impl RenderOnce for SourceStep {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            fields,
            errors,
            attempts,
            pressed,
            on_action,
            ..
        } = self;

        let group_id = use_id(window, cx);
        let source_error = error_of(&errors, FieldName::Source);
        let connection_error = error_of(&errors, FieldName::Connection);
        let has_connection_error = connection_error.is_some();
        let picked = picked_value_of(&fields);
        let connection = fields.connection.clone();
        let pick = {
            let on_action = on_action.clone();
            move |value: String| {
                let source = SOURCES.iter().find(|candidate| candidate.id == value);
                if let Some(source) = source {
                    on_action.call(WizardAction::SourcePicked(source.id));
                }
            }
        };
        let type_connection = move |value: String| {
            on_action.call(WizardAction::Typed(TextField::Connection, value));
        };
        div()
            .look(Look::new().flex().flex_col().gap_4())
            .child(
                div()
                    .look(Look::new().flex().flex_col().gap_2())
                    .child(
                        RadioGroup::new()
                            .look(
                                Look::new()
                                    .grid_cols(1)
                                    .gap_2()
                                    .at_container(px(448.0), |look| look.grid_cols(2)),
                            )
                            .aria_label("Data source")
                            .value(picked)
                            .on_value_change(pick)
                            .children(SOURCES.iter().enumerate().map(|(index, source)| {
                                div()
                                    .id(source.id)
                                    .look(choice_look_of(pressed, source.id))
                                    .child(
                                        RadioGroupItem::new()
                                            .look(Look::new().order(1).after(|look| {
                                                look.absolute().inset_0().rounded(theme().radius_lg)
                                            }))
                                            .id(format!("{group_id}-{}", source.id))
                                            .value(source.id)
                                            .data("field", field_mark_of(index).is_some()),
                                    )
                                    .child(
                                        BrandTile::new()
                                            .brand(source.brand)
                                            .size(BrandTileSize::Lg),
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
                                                    .r#for(format!("{group_id}-{}", source.id))
                                                    .child(source.name),
                                            )
                                            .child(
                                                div()
                                                    .look(
                                                        Look::new()
                                                            .text_color(theme().muted_foreground)
                                                            .text_xs()
                                                            .line_height(rems(1.0)),
                                                    )
                                                    .child(source.kind),
                                            ),
                                    )
                            })),
                    )
                    .when_some(source_error, |parent, message| {
                        parent.children([attempts].into_iter().map(|attempt| {
                            div()
                                .id(attempt.to_string())
                                .look(lone_error_look())
                                .child(message.clone())
                        }))
                    }),
            )
            .child(
                Field::new()
                    .invalid(has_connection_error)
                    .child(FieldLabel::new().child("Connection name"))
                    .child(
                        Input::new()
                            .data("field", true)
                            .data("field=connection", true)
                            .value(connection)
                            .on_value_change(type_connection),
                    )
                    .children(
                        RefusedError::new()
                            .when_some(connection_error, |parent, message| parent.message(message))
                            .attempts(attempts)
                            .roots(window, cx),
                    ),
            )
    }
}

fn ends_an_address(value: &str) -> bool {
    let last = value.chars().next_back();
    last.is_some_and(is_separator)
}

fn is_box_empty_of(fields: &Fields) -> bool {
    let draft = fields.invite_draft.trim();
    draft.is_empty()
}

fn segment_of(role: &RoleName) -> Segment {
    Segment::new(role.value, role.label)
}

fn role_segments() -> Vec<Segment> {
    let segments = ROLES.iter().map(segment_of);
    segments.collect()
}

pub struct TeamStep {
    key: Key,
    fields: Fields,
    errors: Errors,
    attempts: u32,
    pressed: Option<&'static str>,
    on_action: EventHandler<WizardAction>,
    on_remove_invite: EventHandler<String>,
}

component!(TeamStep);

#[allow(dead_code)]
impl TeamStep {
    #[track_caller]
    pub fn new(fields: Fields) -> Self {
        Self {
            key: Key::here(),
            fields,
            errors: Default::default(),
            attempts: 0,
            pressed: None,
            on_action: Callback::new(|_| {}),
            on_remove_invite: Callback::new(|_| {}),
        }
    }

    pub fn errors(mut self, errors: Errors) -> Self {
        self.errors = errors;
        self
    }

    pub fn attempts(mut self, attempts: u32) -> Self {
        self.attempts = attempts;
        self
    }

    pub fn pressed(mut self, pressed: &'static str) -> Self {
        self.pressed = Some(pressed);
        self
    }

    pub fn on_action(mut self, on_action: impl Fn(WizardAction) + 'static) -> Self {
        self.on_action = Callback::new(on_action);
        self
    }

    pub fn on_remove_invite(mut self, on_remove_invite: impl Fn(String) + 'static) -> Self {
        self.on_remove_invite = Callback::new(on_remove_invite);
        self
    }
}

impl RenderOnce for TeamStep {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            fields,
            errors,
            attempts,
            pressed,
            on_action,
            on_remove_invite,
            ..
        } = self;

        let invites_error = error_of(&errors, FieldName::Invites);
        let has_invites_error = invites_error.is_some();
        let has_invites = !fields.invites.is_empty();
        let is_box_empty = is_box_empty_of(&fields);
        let is_add_pressed = pressed == Some("add-invite");
        let add_look = cn([
            Look::new().flex_shrink_0(),
            pressed_quiet_of(is_add_pressed),
        ]);
        let draft = fields.invite_draft.clone();
        let role = fields.role.to_string();
        let type_address = {
            let on_action = on_action.clone();
            move |value: String| {
                let is_ended = ends_an_address(&value);
                on_action.call(WizardAction::Typed(TextField::InviteDraft, value));
                if is_ended {
                    on_action.call(WizardAction::InviteCommitted);
                }
            }
        };
        let add_on_enter = {
            let on_action = on_action.clone();
            move |event: KeyDownEvent| {
                let is_enter = html::key_of(&event) == WebKey::Enter;
                if !is_enter || is_box_empty {
                    return;
                }
                prevent_default();
                on_action.call(WizardAction::InviteCommitted);
            }
        };
        let change_role = {
            let on_action = on_action.clone();
            move |value: String| {
                let role = ROLES.iter().find(|candidate| candidate.value == value);
                if let Some(role) = role {
                    on_action.call(WizardAction::RolePicked(role.value));
                }
            }
        };
        div()
            .look(Look::new().flex().flex_col().gap_4())
            .child(
                Field::new()
                    .invalid(has_invites_error)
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
                                    .on_click(move |_| {
                                        on_action.call(WizardAction::InviteCommitted)
                                    })
                                    .child("Add"),
                            ),
                    )
                    .children(
                        RefusedError::new()
                            .when_some(invites_error, |parent, message| parent.message(message))
                            .attempts(attempts)
                            .roots(window, cx),
                    )
                    .when(!has_invites_error, |parent| {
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
                                    .children(fields.invites.iter().map(|address| {
                                        let removed = address.clone();
                                        div()
                                            .id(address.clone())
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
                                                    .child(address.clone()),
                                            )
                                            .child(
                                                html::button()
                                                    .look(remove_look())
                                                    .aria_label(format!("Remove {address}"))
                                                    .on_click({
                                                        let on_remove_invite =
                                                            on_remove_invite.clone();
                                                        move |_| {
                                                            on_remove_invite.call(removed.clone())
                                                        }
                                                    })
                                                    .child(
                                                        XIcon::new().look(Look::new().size_3p5()),
                                                    ),
                                            )
                                            .into_any_element()
                                    })),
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
            .child(
                div()
                    .look(Look::new().flex().flex_col().items_start().gap_1p5())
                    .child(div().look(label_recipe()).child("They join as"))
                    .child(
                        Segments::new()
                            .value(role)
                            .segments(role_segments())
                            .on_value_change(change_role)
                            .label("Role of the people you invite"),
                    ),
            )
    }
}
