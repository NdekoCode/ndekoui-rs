use gpui::Role;
use ndekoui_gpui::control::prevent_default;
use ndekoui_gpui::effect::{on_cleanup, start_timeout, use_cleanup_effect};
use ndekoui_gpui::icons::{LoaderCircleIcon, SendIcon};
use ndekoui_gpui::motion::{
    CubicBezier, PresenceMotion, PresenceRow, Target, Transition, use_layout_slide,
    use_row_presence, use_swap,
};
use ndekoui_gpui::number_format::{NumberFormat, NumberFormatOptions, NumberLocale};
use ndekoui_gpui::prelude::*;
use ndekoui_gpui::text_field::FormEvent;
use ndekoui_gpui::{control, html, page};

use crate::components::ui::animated_size::AnimatedSize;
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::components::ui::field::{ErrorMatch, Field, FieldDescription, FieldError, FieldLabel};
use crate::components::ui::input::Input;
use crate::components::ui::label::label_recipe;
use crate::components::ui::select::{
    ItemLabel, Select, SelectContent, SelectItem, SelectTrigger, SelectValue,
};
use crate::components::ui::status_orb::{StatusOrb, StatusOrbTone};
use crate::components::ui::textarea::Textarea;

use super::data::{TEAM_SIZES, TeamSize};
use super::validation::{
    ContactErrors, ContactField, ContactValues, MESSAGE_MAX_LENGTH, errors_of,
    first_invalid_field_of, first_name_of, utf16_length,
};

const SEND_DELAY_MS: u64 = 1200;

const PANEL_TRANSITION: Transition = Transition::tween(0.2, CubicBezier::new(0.23, 1.0, 0.32, 1.0));

const LABEL_TRANSITION: Transition = Transition::spring(0.3, 0.0);

const MESSAGE_PLACEHOLDER: &str = "We answer about 200 emails a week with four people and want to stop replying twice to the same customer.";

const PANEL_HIDDEN: Target = Target {
    opacity: Some(0.0),
    scale: Some(0.98),
    blur: Some(2.0),
    ..Target::NONE
};

const ICON_HIDDEN: Target = Target {
    opacity: Some(0.0),
    scale: Some(0.6),
    blur: Some(2.0),
    ..Target::NONE
};

const SHOWN: Target = Target {
    opacity: Some(1.0),
    scale: Some(1.0),
    blur: Some(0.0),
    ..Target::NONE
};

const PANEL_VARIANTS: PresenceMotion = PresenceMotion {
    initial: PANEL_HIDDEN,
    animate: SHOWN,
    exit: PANEL_HIDDEN,
    transition: PANEL_TRANSITION,
    delay: 0.0,
    exit_transition: PANEL_TRANSITION,
    exit_delay: 0.0,
};

const ICON_VARIANTS: PresenceMotion = PresenceMotion {
    initial: ICON_HIDDEN,
    animate: SHOWN,
    exit: ICON_HIDDEN,
    transition: PANEL_TRANSITION,
    delay: 0.0,
    exit_transition: PANEL_TRANSITION,
    exit_delay: 0.0,
};

const FADE_HIDDEN: Target = Target {
    opacity: Some(0.0),
    ..Target::NONE
};

const FADE_VARIANTS: PresenceMotion = PresenceMotion {
    initial: FADE_HIDDEN,
    animate: Target {
        opacity: Some(1.0),
        ..Target::NONE
    },
    exit: FADE_HIDDEN,
    transition: PANEL_TRANSITION,
    delay: 0.0,
    exit_transition: PANEL_TRANSITION,
    exit_delay: 0.0,
};

#[derive(Clone, Copy, PartialEq, Eq)]
enum Status {
    Editing,
    Sending,
    Sent,
}

fn panel_variants_of(should_reduce_motion: bool) -> PresenceMotion {
    if should_reduce_motion {
        return FADE_VARIANTS;
    }
    PANEL_VARIANTS
}

fn icon_variants_of(should_reduce_motion: bool) -> PresenceMotion {
    if should_reduce_motion {
        return FADE_VARIANTS;
    }
    ICON_VARIANTS
}

fn send_label_of(is_sending: bool) -> &'static str {
    if is_sending {
        return "Sending";
    }
    "Send message"
}

fn glyph_of(is_sending: bool) -> AnyElement {
    if is_sending {
        return LoaderCircleIcon::new()
            .look(Look::new().animate(Animation::Spin))
            .into_any_element();
    }
    SendIcon::new().into_any_element()
}

fn selected_value_of(value: &str) -> Option<String> {
    if value.is_empty() {
        return None;
    }
    Some(value.to_string())
}

fn invalid_mark_of(is_invalid: bool) -> Option<&'static str> {
    if is_invalid {
        return Some("");
    }
    None
}

fn readonly_if(is_busy: bool) -> Option<bool> {
    if is_busy {
        return Some(true);
    }
    None
}

fn count_text_of(count: u32) -> String {
    let options = NumberFormatOptions::new();
    let format = NumberFormat::new(NumberLocale::En, &options);
    let Ok(format) = format else {
        return count.to_string();
    };
    let value = f64::from(count);
    format.format(value)
}

fn message_count_of(message: &str) -> String {
    let length = utf16_length(message);
    let length_text = count_text_of(length);
    let limit_text = count_text_of(MESSAGE_MAX_LENGTH);
    format!("{length_text} of {limit_text} characters")
}

fn team_size_label_of(size: &TeamSize) -> ItemLabel {
    ItemLabel::new(size.value, size.label)
}

fn team_size_items() -> Vec<ItemLabel> {
    TEAM_SIZES.iter().map(team_size_label_of).collect()
}

fn selector_of(field: ContactField) -> &'static str {
    match field {
        ContactField::Name => "[data-contact=\"name\"]",
        ContactField::Email => "[data-contact=\"email\"]",
        ContactField::Company => "[data-contact=\"company\"]",
        ContactField::TeamSize => "[data-contact=\"team-size\"]",
        ContactField::Message => "[data-contact=\"message\"]",
    }
}

fn focus_field(message_id: &str, field: ContactField) {
    let selector = selector_of(field);
    focus_field_script(&message_id.to_string(), &selector.to_string());
}

fn mark_sent(status: Signal<Status>) {
    status.set(Status::Sent);
}

#[derive(Clone, Copy, PartialEq)]
struct ContactState {
    values: Signal<ContactValues>,
    errors: Signal<ContactErrors>,
    has_tried_submit: Signal<bool>,
    status: Signal<Status>,
}

impl ContactState {
    fn use_new(window: &mut Window, cx: &mut App) -> Self {
        Self {
            values: use_signal(window, cx, ContactValues::default),
            errors: use_signal(window, cx, ContactErrors::default),
            has_tried_submit: use_signal(window, cx, || false),
            status: use_signal(window, cx, || Status::Editing),
        }
    }

    fn update_value(self, field: ContactField, value: String) {
        let next_values = self.values.peek().with_value(field, value);
        self.values.set(next_values);
        let has_tried_submit = *self.has_tried_submit.peek();
        if !has_tried_submit {
            return;
        }
        let next_errors = errors_of(&self.values.peek());
        self.errors.set(next_errors);
    }

    fn submit(self, message_id: &str) {
        let is_busy = *self.status.peek() != Status::Editing;
        if is_busy {
            return;
        }
        let next_errors = errors_of(&self.values.peek());
        let first_invalid_field = first_invalid_field_of(&next_errors);
        self.has_tried_submit.set(true);
        self.errors.set(next_errors);
        if let Some(field) = first_invalid_field {
            focus_field(message_id, field);
            return;
        }
        self.status.set(Status::Sending);
    }

    fn start_over(self) {
        self.values.set(ContactValues::default());
        self.errors.set(ContactErrors::default());
        self.has_tried_submit.set(false);
        self.status.set(Status::Editing);
    }
}

struct GlyphRow {
    key: Key,
    is_sending: bool,
    presence: PresenceRow,
    motion: PresenceMotion,
}

component!(GlyphRow);

impl GlyphRow {
    #[track_caller]
    pub fn new(presence: PresenceRow, motion: PresenceMotion) -> Self {
        Self {
            key: Key::here(),
            is_sending: false,
            presence,
            motion,
        }
    }

    pub fn is_sending(mut self, is_sending: bool) -> Self {
        self.is_sending = is_sending;
        self
    }
}

impl RenderOnce for GlyphRow {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            is_sending,
            presence,
            motion,
            ..
        } = self;

        let presence = use_row_presence(window, cx, presence, motion);
        let glyph = glyph_of(is_sending);
        div()
            .look(cn([Look::new().flex(), presence.look()]))
            .child(glyph)
            .carried(presence)
    }
}

struct SentPanel {
    key: Key,
    presence: PresenceRow,
    motion: PresenceMotion,
    form: ContactState,
}

component!(SentPanel);

impl SentPanel {
    #[track_caller]
    pub fn new(presence: PresenceRow, motion: PresenceMotion, form: ContactState) -> Self {
        Self {
            key: Key::here(),
            presence,
            motion,
            form,
        }
    }
}

impl RenderOnce for SentPanel {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            presence,
            motion,
            form,
            ..
        } = self;

        let presence = use_row_presence(window, cx, presence, motion);
        let sent_values = use_hook(window, cx, || form.values.peek().clone());
        let first_name = first_name_of(&sent_values.name);
        let reply_email = sent_values.email.trim();
        div()
            .look(cn([
                Look::new()
                    .flex()
                    .flex_col()
                    .items_start()
                    .gap_4()
                    .py_6()
                    .sm(|look| look.py_10()),
                presence.look(),
            ]))
            .role(Role::Status)
            .child(StatusOrb::new().tone(StatusOrbTone::Success))
            .child(
                div()
                    .look(Look::new().flex().flex_col().gap_1p5())
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .text_lg()
                                    .line_height(rems(1.75))
                                    .font_weight(FontWeight::SEMIBOLD),
                            )
                            .child("Message sent"),
                    )
                    .child(
                        html::inline()
                            .look(
                                Look::new()
                                    .text_color(theme().muted_foreground)
                                    .max_w(rems(28.0))
                                    .text_size(px(13.0)),
                            )
                            .child(format!(
                                "Thanks, {first_name}. Someone from the team replies to "
                            ))
                            .child(
                                div()
                                    .look(
                                        Look::new()
                                            .text_color(theme().foreground)
                                            .font_weight(FontWeight::MEDIUM),
                                    )
                                    .child(reply_email.to_string()),
                            )
                            .child(" within one working day."),
                    ),
            )
            .child(
                Button::new()
                    .variant(ButtonVariant::Outline)
                    .on_click(move |_| form.start_over())
                    .child("Send another message"),
            )
            .carried(presence)
    }
}

struct FormPanel {
    key: Key,
    presence: PresenceRow,
    motion: PresenceMotion,
    form: ContactState,
    message_id: String,
}

component!(FormPanel);

impl FormPanel {
    #[track_caller]
    pub fn new(presence: PresenceRow, motion: PresenceMotion, form: ContactState) -> Self {
        Self {
            key: Key::here(),
            presence,
            motion,
            form,
            message_id: String::new(),
        }
    }

    pub fn message_id(mut self, message_id: impl Into<String>) -> Self {
        self.message_id = message_id.into();
        self
    }
}

impl RenderOnce for FormPanel {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            presence,
            motion,
            form,
            message_id,
            ..
        } = self;

        let presence = use_row_presence(window, cx, presence, motion);
        let should_reduce_motion = use_prefers_reduced_motion(window, cx);
        let reduce = should_reduce_motion();
        let icon_motion = icon_variants_of(reduce);
        let values = form.values.cloned();
        let errors = form.errors.cloned();
        let status = (form.status)();
        let is_busy = status != Status::Editing;
        let send_label = send_label_of(is_busy);
        let slide = use_layout_slide(window, cx);
        slide.follow(send_label, &LABEL_TRANSITION, reduce);
        let glyphs = use_swap(window, cx, &is_busy, |is_busy: &bool| *is_busy);
        let glyph_rows = glyphs.rows();
        let label_id = use_id(window, cx);
        let has_name_error = errors.name.is_some();
        let has_email_error = errors.email.is_some();
        let has_team_size_error = errors.team_size.is_some();
        let has_message_error = errors.message.is_some();
        let name_error = errors.name.unwrap_or_default();
        let email_error = errors.email.unwrap_or_default();
        let team_size_error = errors.team_size.unwrap_or_default();
        let message_error = errors.message.unwrap_or_default();
        let selected_team_size = selected_value_of(&values.team_size);
        let message_count = message_count_of(&values.message);
        let hint_id = format!("{message_id}-hint");
        let error_id = format!("{message_id}-error");
        let label_for = message_id.clone();
        let submit = {
            let form = form.clone();
            move |_: FormEvent| {
                prevent_default();
                form.submit(&message_id);
            }
        };
        let change_team_size = {
            let form = form.clone();
            move |value: Option<String>| {
                let next_value = value.unwrap_or_default();
                form.update_value(ContactField::TeamSize, next_value);
            }
        };
        control::form(
            submit,
            div()
                .look(cn([Look::new().flex().flex_col().gap_5(), presence.look()]))
                .child(
                    div()
                        .look(Look::new().grid().gap_5().sm(|look| look.grid_cols(2)))
                        .child(
                            Field::new()
                                .invalid(has_name_error)
                                .child(FieldLabel::new().child("Name"))
                                .child(
                                    Input::new()
                                        .data("contact=name", true)
                                        .placeholder("Amara Okafor")
                                        .value(values.name.clone())
                                        .on_value_change({
                                            let form = form.clone();
                                            move |text: String| {
                                                form.update_value(ContactField::Name, text)
                                            }
                                        })
                                        .readonly(readonly_if(is_busy).is_some()),
                                )
                                .when(has_name_error, |parent| {
                                    parent.child(
                                        FieldError::new()
                                            .matching(ErrorMatch::Always)
                                            .child(name_error),
                                    )
                                }),
                        )
                        .child(
                            Field::new()
                                .invalid(has_email_error)
                                .child(FieldLabel::new().child("Work email"))
                                .child(
                                    Input::new()
                                        .r#type("email")
                                        .data("contact=email", true)
                                        .placeholder("amara@company.com")
                                        .value(values.email.clone())
                                        .on_value_change({
                                            let form = form.clone();
                                            move |text: String| {
                                                form.update_value(ContactField::Email, text)
                                            }
                                        })
                                        .readonly(readonly_if(is_busy).is_some()),
                                )
                                .when(has_email_error, |parent| {
                                    parent.child(
                                        FieldError::new()
                                            .matching(ErrorMatch::Always)
                                            .child(email_error),
                                    )
                                }),
                        )
                        .child(
                            Field::new()
                                .child(
                                    FieldLabel::new().child("Company").child(
                                        div()
                                            .look(
                                                Look::new()
                                                    .text_color(theme().muted_foreground)
                                                    .font_weight(FontWeight::NORMAL),
                                            )
                                            .child("Optional"),
                                    ),
                                )
                                .child(
                                    Input::new()
                                        .data("contact=company", true)
                                        .placeholder("Okafor Bakery")
                                        .value(values.company.clone())
                                        .on_value_change({
                                            let form = form.clone();
                                            move |text: String| {
                                                form.update_value(ContactField::Company, text)
                                            }
                                        })
                                        .readonly(readonly_if(is_busy).is_some()),
                                ),
                        )
                        .child(
                            Field::new()
                                .invalid(has_team_size_error)
                                .child(FieldLabel::new().child("Team size"))
                                .child(
                                    Select::new()
                                        .items(team_size_items())
                                        .value(selected_team_size)
                                        .on_value_change(change_team_size)
                                        .read_only(is_busy)
                                        .name("teamSize")
                                        .child(
                                            SelectTrigger::new()
                                                .data("contact=team-size", true)
                                                .child(
                                                    SelectValue::new().placeholder("Pick a size"),
                                                ),
                                        )
                                        .child(SelectContent::new().children(
                                            TEAM_SIZES.iter().map(|size| {
                                                SelectItem::new()
                                                    .key(size.value)
                                                    .value(size.value)
                                                    .child(size.label)
                                            }),
                                        )),
                                )
                                .when(has_team_size_error, |parent| {
                                    parent.child(
                                        FieldError::new()
                                            .matching(ErrorMatch::Always)
                                            .child(team_size_error),
                                    )
                                }),
                        ),
                )
                .child(
                    Field::new()
                        .invalid(has_message_error)
                        .child(
                            html::label()
                                .look(label_recipe())
                                .id(label_id)
                                .r#for(label_for.clone())
                                .data("slot=field-label", true)
                                .data("invalid", invalid_mark_of(has_message_error).is_some())
                                .child("How can we help?"),
                        )
                        .child(
                            Textarea::new()
                                .look(Look::new().min_h(rems(7.0)))
                                .id(label_for.clone())
                                .rows(4)
                                .maxlength(MESSAGE_MAX_LENGTH)
                                .data("contact=message", true)
                                .placeholder(MESSAGE_PLACEHOLDER)
                                .value(values.message.clone())
                                .on_value_change(move |text: String| {
                                    form.update_value(ContactField::Message, text)
                                })
                                .readonly(readonly_if(is_busy).is_some())
                                .aria_invalid(has_message_error),
                        )
                        .when(has_message_error, |parent| {
                            parent.child(
                                FieldError::new()
                                    .id(error_id)
                                    .matching(ErrorMatch::Always)
                                    .child(message_error),
                            )
                        })
                        .child(
                            FieldDescription::new()
                                .look(Look::new().tabular())
                                .id(hint_id)
                                .child(message_count),
                        ),
                )
                .child(
                    div()
                        .look(
                            Look::new()
                                .flex()
                                .flex_col_reverse()
                                .gap_3()
                                .sm(|look| look.flex_row().items_center().justify_between()),
                        )
                        .child(
                            div()
                                .look(
                                    Look::new()
                                        .text_color(theme().muted_foreground)
                                        .text_xs()
                                        .line_height(rems(1.0)),
                                )
                                .child("We only use these details to answer you"),
                        )
                        .child(
                            Button::new()
                                .look(Look::new().when_data("disabled", |look| look.opacity(1.0)))
                                .r#type("submit")
                                .size(ButtonSize::Lg)
                                .disabled(is_busy)
                                .focusable_when_disabled(true)
                                .children(glyph_rows.into_iter().map(|row| {
                                    GlyphRow::new(row.presence, icon_motion)
                                        .key(row.key.to_string())
                                        .is_sending(row.item)
                                }))
                                .child(div().child(send_label)),
                        ),
                )
                .carried(presence),
        )
    }
}

pub struct ContactForm {
    key: Key,
}

component!(ContactForm);
ndekoui_gpui::default_new!(ContactForm);

#[allow(dead_code)]
impl ContactForm {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for ContactForm {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let form = ContactState::use_new(window, cx);
        let status = form.status;
        let should_reduce_motion = use_prefers_reduced_motion(window, cx);
        let panel_motion = panel_variants_of(should_reduce_motion());
        let message_id = use_id(window, cx);
        let is_sent = status() == Status::Sent;
        use_cleanup_effect(window, cx, move || {
            let is_sending = status() == Status::Sending;
            if !is_sending {
                return;
            }
            let timer = start_timeout(
                {
                    let status = status.clone();
                    move || mark_sent(status)
                },
                SEND_DELAY_MS,
            );
            on_cleanup(move || timer.clear());
        });
        let panels = use_swap(window, cx, &is_sent, |is_sent: &bool| *is_sent);
        let panel_rows = panels.rows();
        div()
            .look(
                Look::new()
                    .bg(theme().card)
                    .ring(theme().hairline, theme().border)
                    .rounded(theme().radius_xl)
                    .p_5()
                    .shadow_css(&[BoxShadow::new(px(0.0), px(1.0), black().opacity(0.04))
                        .blur_radius(px(2.0))])
                    .sm(|look| look.p_7())
                    .dark(|look| look.bg(theme().foreground.opacity(0.03))),
            )
            .child(
                AnimatedSize::new()
                    .content_look(Look::new().relative())
                    .children(panel_rows.into_iter().map(|row| {
                        if row.item {
                            return SentPanel::new(row.presence, panel_motion, form)
                                .key(row.key.to_string())
                                .into_any_element();
                        }
                        FormPanel::new(row.presence, panel_motion, form)
                            .key(row.key.to_string())
                            .message_id(message_id.clone())
                            .into_any_element()
                    })),
            )
    }
}

pub(super) fn focus_field_script(_message_id: &str, selector: &str) {
    page::focus_on(selector);
}
