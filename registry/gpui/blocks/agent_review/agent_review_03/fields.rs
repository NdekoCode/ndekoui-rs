use gpui::{FocusHandle, KeyDownEvent, Role};
use ndekoui_gpui::html::WebKey;
use ndekoui_gpui::json::JsonValue;
use ndekoui_gpui::motion::{PresenceMode, PresenceRow, use_presence_list, use_row_presence};
use ndekoui_gpui::prelude::*;
use ndekoui_gpui::{control, html};

use crate::components::lib::demonstration::pressed_solid_of;
use crate::components::lib::motion_presets::row_presence_of;
use crate::components::ui::badge::{Badge, BadgeVariant};
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::components::ui::chat_motion::{Fold, Swap};
use crate::components::ui::json_view::JsonView;

use super::data::{ExtractField, FIELDS, FieldId, FieldType, is_low_confidence};
use super::session::{ExtractState, ReviewStatus, review_of, value_of};

fn row_button_look() -> Look {
    Look::new()
        .flex()
        .min_h_11()
        .w_full()
        .cursor_pointer()
        .items_center()
        .gap_3()
        .rounded(theme().radius_lg)
        .px_2()
        .py_1p5()
        .text_left()
        .focus_visible(|look| look.ring(px(3.0), theme().ring.opacity(0.25)))
}

fn draft_field_look() -> Look {
    Look::new()
        .bg(theme().card)
        .ring(theme().hairline, theme().foreground.opacity(0.15))
        .h_7()
        .min_w_0()
        .flex_1()
        .rounded(theme().radius_md)
        .px_2()
        .text_base()
        .line_height(rems(1.5))
        .focus_visible(|look| look.ring(px(3.0), theme().ring.opacity(0.25)))
        .md(|look| look.text_size(px(13.0)))
        .dark(|look| look.bg(theme().foreground.opacity(0.04)))
}

fn review_word_of(review: ReviewStatus) -> &'static str {
    match review {
        ReviewStatus::Pending => "Needs a look",
        ReviewStatus::Confirmed => "Confirmed",
        ReviewStatus::Edited => "Edited",
    }
}

fn confidence_variant_of(field: &ExtractField, review: ReviewStatus) -> BadgeVariant {
    let is_settled = review != ReviewStatus::Pending;
    let is_unsure = is_low_confidence(field) && !is_settled;
    if is_unsure {
        return BadgeVariant::Warning;
    }
    BadgeVariant::Success
}

fn chip_text_of(field: &ExtractField, review: ReviewStatus) -> String {
    let is_settled = review != ReviewStatus::Pending;
    let is_answered = is_low_confidence(field) && is_settled;
    if is_answered {
        return review_word_of(review).to_string();
    }
    format!("{}%", field.confidence)
}

fn row_tone_of(is_active: bool) -> Look {
    if is_active {
        return Look::new().bg(theme().primary.opacity(0.1));
    }
    Look::new().hover(|look| look.bg(theme().foreground.opacity(0.04)))
}

fn needs_look_of(field: &ExtractField, review: ReviewStatus) -> bool {
    let is_pending = review == ReviewStatus::Pending;
    is_low_confidence(field) && is_pending
}

fn is_confirm_of(pressed: Option<&'static str>, id: FieldId) -> bool {
    let Some(control) = pressed else {
        return false;
    };
    control.strip_prefix("confirm-") == Some(id.key())
}

fn trimmed_of(draft: Option<&String>) -> String {
    let Some(draft) = draft else {
        return String::new();
    };
    draft.trim().to_string()
}

fn save_draft(
    draft: Signal<Option<String>>,
    id: FieldId,
    on_edit: EventHandler<(FieldId, String)>,
) {
    let current = draft();
    let next = trimmed_of(current.as_ref());
    draft.set(None);
    if next.is_empty() {
        return;
    }
    on_edit.call((id, next));
}

struct FlaggedBody {
    key: Key,
    field: &'static ExtractField,
    value: String,
    is_pressed: bool,
    on_confirm: EventHandler<FieldId>,
    on_edit: EventHandler<(FieldId, String)>,
}

component!(FlaggedBody);

impl FlaggedBody {
    #[track_caller]
    pub fn new(field: &'static ExtractField) -> Self {
        Self {
            key: Key::here(),
            field,
            value: String::new(),
            is_pressed: false,
            on_confirm: Callback::new(|_| {}),
            on_edit: Callback::new(|_| {}),
        }
    }

    pub fn value(mut self, value: impl Into<String>) -> Self {
        self.value = value.into();
        self
    }

    pub fn is_pressed(mut self, is_pressed: bool) -> Self {
        self.is_pressed = is_pressed;
        self
    }

    pub fn on_confirm(mut self, on_confirm: impl Fn(FieldId) + 'static) -> Self {
        self.on_confirm = Callback::new(on_confirm);
        self
    }

    pub fn on_edit(mut self, on_edit: impl Fn((FieldId, String)) + 'static) -> Self {
        self.on_edit = Callback::new(on_edit);
        self
    }
}

impl RenderOnce for FlaggedBody {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            field,
            value,
            is_pressed,
            on_confirm,
            on_edit,
            ..
        } = self;

        let draft = use_signal(window, cx, || None::<String>);
        let draft_text = draft();
        let is_editing = draft_text.is_some();
        let draft_text = draft_text.unwrap_or_default();
        let confirm_look = pressed_solid_of(is_pressed);
        let id = field.id;
        let edit_value = value.clone();
        let focus_on_mount = move |event: FocusHandle| {
            spawn(async move {
                control::focus(&event);
            });
        };
        let handle_keys = {
            let id = id.clone();
            let on_edit = on_edit.clone();
            move |event: KeyDownEvent| {
                let key = html::key_of(&event);
                if key == WebKey::Enter {
                    save_draft(draft, id, on_edit.clone());
                }
                if key == WebKey::Escape {
                    draft.set(None);
                }
            }
        };

        div()
            .look(Look::new().flex().flex_col().gap_2().px_2().pb_2())
            .child(
                div()
                    .look(
                        Look::new()
                            .text_color(theme().warning_foreground)
                            .text_xs()
                            .line_height(rems(1.0)),
                    )
                    .children(field.reason),
            )
            .when(!is_editing, |parent| {
                parent.child(
                    div()
                        .look(Look::new().flex().items_center().gap_2())
                        .child(
                            Button::new()
                                .look(confirm_look)
                                .r#type("button")
                                .size(ButtonSize::Sm)
                                .on_click({
                                    let id = id.clone();
                                    move |_| on_confirm.call(id)
                                })
                                .child(format!("Confirm {value}")),
                        )
                        .child(
                            Button::new()
                                .r#type("button")
                                .size(ButtonSize::Sm)
                                .variant(ButtonVariant::Outline)
                                .on_click(move |_| draft.set(Some(edit_value.clone())))
                                .child("Edit"),
                        ),
                )
            })
            .when(is_editing, |parent| {
                parent.child(
                    div()
                        .look(Look::new().flex().items_center().gap_2())
                        .child(
                            html::input()
                                .look(draft_field_look())
                                .value(draft_text)
                                .aria_label(format!("{}, corrected value", field.label))
                                .on_input(move |event| draft.set(Some(event.value())))
                                .on_key_down(handle_keys)
                                .on_mounted(focus_on_mount),
                        )
                        .child(
                            Button::new()
                                .r#type("button")
                                .size(ButtonSize::Sm)
                                .on_click(move |_| save_draft(draft, id, on_edit.clone()))
                                .child("Save"),
                        ),
                )
            })
    }
}

struct FieldRow {
    key: Key,
    field: &'static ExtractField,
    presence: PresenceRow,
    review: ReviewStatus,
    value: String,
    is_active: bool,
    is_pressed: bool,
    on_point: EventHandler<Option<FieldId>>,
    on_pick: EventHandler<FieldId>,
    on_confirm: EventHandler<FieldId>,
    on_edit: EventHandler<(FieldId, String)>,
}

component!(FieldRow);

impl FieldRow {
    #[track_caller]
    pub fn new(field: &'static ExtractField, presence: PresenceRow, review: ReviewStatus) -> Self {
        Self {
            key: Key::here(),
            field,
            presence,
            review,
            value: String::new(),
            is_active: false,
            is_pressed: false,
            on_point: Callback::new(|_| {}),
            on_pick: Callback::new(|_| {}),
            on_confirm: Callback::new(|_| {}),
            on_edit: Callback::new(|_| {}),
        }
    }

    pub fn value(mut self, value: impl Into<String>) -> Self {
        self.value = value.into();
        self
    }

    pub fn is_active(mut self, is_active: bool) -> Self {
        self.is_active = is_active;
        self
    }

    pub fn is_pressed(mut self, is_pressed: bool) -> Self {
        self.is_pressed = is_pressed;
        self
    }

    pub fn on_point(mut self, on_point: impl Fn(Option<FieldId>) + 'static) -> Self {
        self.on_point = Callback::new(on_point);
        self
    }

    pub fn on_pick(mut self, on_pick: impl Fn(FieldId) + 'static) -> Self {
        self.on_pick = Callback::new(on_pick);
        self
    }

    pub fn on_confirm(mut self, on_confirm: impl Fn(FieldId) + 'static) -> Self {
        self.on_confirm = Callback::new(on_confirm);
        self
    }

    pub fn on_edit(mut self, on_edit: impl Fn((FieldId, String)) + 'static) -> Self {
        self.on_edit = Callback::new(on_edit);
        self
    }
}

impl RenderOnce for FieldRow {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            field,
            presence,
            review,
            value,
            is_active,
            is_pressed,
            on_point,
            on_pick,
            on_confirm,
            on_edit,
            ..
        } = self;

        let should_reduce_motion = use_prefers_reduced_motion(window, cx);
        let motion = row_presence_of(should_reduce_motion());
        let presence = use_row_presence(window, cx, presence, motion);
        let id = field.id;
        let needs_look = needs_look_of(field, review);
        let chip_text = chip_text_of(field, review);
        let variant = confidence_variant_of(field, review);
        let tone_look = cn([
            Look::new()
                .rounded(theme().radius_lg)
                .transition(Moves::COLORS, 150, Curve::Default),
            row_tone_of(is_active),
        ]);

        div()
            .look(cn([Look::new().overflow_hidden(), presence.look()]))
            .child(
                div()
                    .look(tone_look)
                    .child(
                        html::button()
                            .look(row_button_look())
                            .data("row", true)
                            .data(format!("row={}", id.key()), true)
                            .on_mouse_enter({
                                let id = id.clone();
                                let on_point = on_point.clone();
                                move |_| on_point.call(Some(id))
                            })
                            .on_mouse_leave({
                                let on_point = on_point.clone();
                                move |_| on_point.call(None)
                            })
                            .on_focus({
                                let id = id.clone();
                                let on_point = on_point.clone();
                                move |_| on_point.call(Some(id))
                            })
                            .on_blur(move |_| on_point.call(None))
                            .on_click(move |_| on_pick.call(id))
                            .child(
                                div()
                                    .look(
                                        Look::new()
                                            .flex()
                                            .min_w_0()
                                            .flex_1()
                                            .flex_col()
                                            .line_height(relative(1.25)),
                                    )
                                    .child(
                                        div()
                                            .look(
                                                Look::new()
                                                    .text_color(theme().muted_foreground)
                                                    .text_xs()
                                                    .line_height(rems(1.0)),
                                            )
                                            .child(field.label),
                                    )
                                    .child(
                                        div()
                                            .look(
                                                Look::new()
                                                    .truncate()
                                                    .text_size(px(13.0))
                                                    .font_weight(FontWeight::MEDIUM)
                                                    .tabular(),
                                            )
                                            .child(value.clone()),
                                    ),
                            )
                            .child(
                                Badge::new().variant(variant).child(
                                    Swap::new()
                                        .look(Look::new().tabular())
                                        .swap_key(chip_text.clone())
                                        .content(move || chip_text.clone()),
                                ),
                            ),
                    )
                    .child(
                        Fold::new().open(needs_look).child(
                            FlaggedBody::new(field)
                                .value(value.clone())
                                .is_pressed(is_pressed)
                                .on_confirm(move |event| on_confirm.call(event))
                                .on_edit(move |event| on_edit.call(event)),
                        ),
                    ),
            )
            .carried(presence)
    }
}

fn read_fields_of(state: &ExtractState) -> Vec<&'static ExtractField> {
    FIELDS.iter().take(state.shown).collect()
}

pub struct FieldList {
    key: Key,
    state: ExtractState,
    active_id: Option<FieldId>,
    pressed: Option<&'static str>,
    on_point: EventHandler<Option<FieldId>>,
    on_pick: EventHandler<FieldId>,
    on_confirm: EventHandler<FieldId>,
    on_edit: EventHandler<(FieldId, String)>,
}

component!(FieldList);

#[allow(dead_code)]
impl FieldList {
    #[track_caller]
    pub fn new(state: ExtractState) -> Self {
        Self {
            key: Key::here(),
            state,
            active_id: None,
            pressed: None,
            on_point: Callback::new(|_| {}),
            on_pick: Callback::new(|_| {}),
            on_confirm: Callback::new(|_| {}),
            on_edit: Callback::new(|_| {}),
        }
    }

    pub fn active_id(mut self, active_id: FieldId) -> Self {
        self.active_id = Some(active_id);
        self
    }

    pub fn pressed(mut self, pressed: &'static str) -> Self {
        self.pressed = Some(pressed);
        self
    }

    pub fn on_point(mut self, on_point: impl Fn(Option<FieldId>) + 'static) -> Self {
        self.on_point = Callback::new(on_point);
        self
    }

    pub fn on_pick(mut self, on_pick: impl Fn(FieldId) + 'static) -> Self {
        self.on_pick = Callback::new(on_pick);
        self
    }

    pub fn on_confirm(mut self, on_confirm: impl Fn(FieldId) + 'static) -> Self {
        self.on_confirm = Callback::new(on_confirm);
        self
    }

    pub fn on_edit(mut self, on_edit: impl Fn((FieldId, String)) + 'static) -> Self {
        self.on_edit = Callback::new(on_edit);
        self
    }
}

impl RenderOnce for FieldList {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            state,
            active_id,
            pressed,
            on_point,
            on_pick,
            on_confirm,
            on_edit,
            ..
        } = self;

        let fields = read_fields_of(&state);
        let list = use_presence_list(
            window,
            cx,
            &fields,
            |field: &&'static ExtractField| field.id.key(),
            PresenceMode::Sync,
        );
        let rows = list.rows();

        div()
            .look(Look::new().flex().flex_col())
            .role(Role::List)
            .aria_label("Fields read from the document")
            .children(rows.into_iter().map(|row| {
                FieldRow::new(row.item, row.presence, review_of(&state, row.item.id))
                    .key(row.key)
                    .value(value_of(&state, row.item))
                    .is_active(active_id == Some(row.item.id))
                    .is_pressed(is_confirm_of(pressed, row.item.id))
                    .on_point({
                        let on_point = on_point.clone();
                        move |event| on_point.call(event)
                    })
                    .on_pick({
                        let on_pick = on_pick.clone();
                        move |event| on_pick.call(event)
                    })
                    .on_confirm({
                        let on_confirm = on_confirm.clone();
                        move |event| on_confirm.call(event)
                    })
                    .on_edit({
                        let on_edit = on_edit.clone();
                        move |event| on_edit.call(event)
                    })
            }))
    }
}

fn typed_value_of(field: &ExtractField, value: String) -> JsonValue {
    if field.kind != FieldType::Number {
        return JsonValue::String(value);
    }
    let number = value.parse::<f64>();
    let number = number.unwrap_or(f64::NAN);
    JsonValue::Number(number)
}

fn member_of(state: &ExtractState, field: &ExtractField) -> (&'static str, JsonValue) {
    let value = value_of(state, field);
    let typed = typed_value_of(field, value);
    (field.id.key(), typed)
}

fn record_of(state: &ExtractState) -> JsonValue {
    let read = FIELDS.iter().take(state.shown);
    let members = read.map(|field| member_of(state, field));
    JsonValue::object(members)
}

pub struct JsonPanel {
    key: Key,
    state: ExtractState,
}

component!(JsonPanel);

#[allow(dead_code)]
impl JsonPanel {
    #[track_caller]
    pub fn new(state: ExtractState) -> Self {
        Self {
            key: Key::here(),
            state,
        }
    }
}

impl RenderOnce for JsonPanel {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self { state, .. } = self;

        let record = record_of(&state);

        JsonView::new()
            .look(Look::new().text_xs().line_height(rems(1.0)))
            .value(record)
    }
}

pub struct SchemaPanel {
    key: Key,
}

component!(SchemaPanel);
ndekoui_gpui::default_new!(SchemaPanel);

#[allow(dead_code)]
impl SchemaPanel {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for SchemaPanel {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        div()
            .look(Look::new().flex().flex_col())
            .role(Role::List)
            .aria_label("Schema")
            .children(FIELDS.iter().map(|field| {
                div()
                    .id(field.label)
                    .look(
                        Look::new()
                            .flex()
                            .h_9()
                            .items_center()
                            .justify_between()
                            .gap_3()
                            .px_2()
                            .text_size(px(13.0)),
                    )
                    .child(
                        div()
                            .look(cn([
                                Look::new().font_family(MONO),
                                Look::new()
                                    .truncate()
                                    .font_family(MONO)
                                    .text_xs()
                                    .line_height(rems(1.0)),
                            ]))
                            .child(field.id.key()),
                    )
                    .child(
                        Badge::new()
                            .look(Look::new().font_family(MONO))
                            .variant(BadgeVariant::Secondary)
                            .child(field.kind.name()),
                    )
            }))
    }
}
