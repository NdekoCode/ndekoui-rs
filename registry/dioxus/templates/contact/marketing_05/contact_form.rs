use dioxus::prelude::*;
use ndekoui_dioxus::effect::{on_cleanup, start_timeout, use_cleanup_effect};
use ndekoui_dioxus::icons::{LoaderCircleIcon, SendIcon};
use ndekoui_dioxus::motion::{
    CubicBezier, PresenceMotion, PresenceRow, Target, Transition, use_layout_slide,
    use_row_presence, use_swap,
};
use ndekoui_dioxus::number_format::{NumberFormat, NumberFormatOptions, NumberLocale};
use ndekoui_dioxus::{use_id, use_prefers_reduced_motion};

use crate::components::ui::animated_size::AnimatedSize;
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::components::ui::field::{ErrorMatch, Field, FieldDescription, FieldError, FieldLabel};
use crate::components::ui::input::Input;
use crate::components::ui::label::LABEL_RECIPE;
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

/// The label's `layout` slide. Nothing slides under reduced motion.
const LABEL_TRANSITION: Transition = Transition::spring(0.3, 0.0);

const MESSAGE_PLACEHOLDER: &str = "We answer about 200 emails a week with four people and want to stop replying twice to the same customer.";

/// Finds the form from the message field, whose id the form owns, and
/// focuses the control the selector picks in it.
const FOCUS_FIELD: &str = r#"
const [messageId, selector] = await dioxus.recv();
const form = document.getElementById(messageId)?.closest("form");
form?.querySelector(selector)?.focus();
"#;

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

fn glyph_of(is_sending: bool) -> Element {
    if is_sending {
        return rsx! {
            LoaderCircleIcon { class: "animate-spin" }
        };
    }
    rsx! {
        SendIcon {}
    }
}

fn selected_value_of(value: &str) -> Option<String> {
    if value.is_empty() {
        return None;
    }
    Some(value.to_string())
}

fn described_by_of(hint_id: &str, error_id: &str, has_error: bool) -> String {
    if has_error {
        return format!("{error_id} {hint_id}");
    }
    hint_id.to_string()
}

/// `data-invalid` of the message's label, as the field's label draws it.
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

/// A count as `Intl.NumberFormat('en')` writes it, such as `1,000`.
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

/// The labels the trigger shows for the values of `TEAM_SIZES`.
fn team_size_items() -> Vec<ItemLabel> {
    TEAM_SIZES.iter().map(team_size_label_of).collect()
}

/// The control of `field` in the form. The team size is a select, whose
/// hidden input carries the field's name, so its trigger is the target.
fn selector_of(field: ContactField) -> &'static str {
    match field {
        ContactField::Name => "[name=\"name\"]",
        ContactField::Email => "[name=\"email\"]",
        ContactField::Company => "[name=\"company\"]",
        ContactField::TeamSize => "[data-slot=\"select-trigger\"]",
        ContactField::Message => "[name=\"message\"]",
    }
}

/// Puts the focus on the control of `field` in the form of the message
/// `message_id`.
fn focus_field(message_id: &str, field: ContactField) {
    let selector = selector_of(field);
    let script = document::eval(FOCUS_FIELD);
    let _ = script.send((message_id.to_string(), selector.to_string()));
}

fn mark_sent(mut status: Signal<Status>) {
    status.set(Status::Sent);
}

/// What the form holds, shared by its two panels.
#[derive(Clone, Copy, PartialEq)]
struct ContactState {
    values: Signal<ContactValues>,
    errors: Signal<ContactErrors>,
    has_tried_submit: Signal<bool>,
    status: Signal<Status>,
}

impl ContactState {
    fn use_new() -> Self {
        Self {
            values: use_signal(ContactValues::default),
            errors: use_signal(ContactErrors::default),
            has_tried_submit: use_signal(|| false),
            status: use_signal(|| Status::Editing),
        }
    }

    /// Takes the new value of `field`, and checks the form again once a
    /// send was tried.
    fn update_value(mut self, field: ContactField, value: String) {
        let next_values = self.values.peek().with_value(field, value);
        self.values.set(next_values);
        let has_tried_submit = *self.has_tried_submit.peek();
        if !has_tried_submit {
            return;
        }
        let next_errors = errors_of(&self.values.peek());
        self.errors.set(next_errors);
    }

    /// Checks the form: the focus goes to the first field to fix, else the
    /// message leaves. A form already sending stays as it is.
    fn submit(mut self, message_id: &str) {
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

    fn start_over(mut self) {
        self.values.set(ContactValues::default());
        self.errors.set(ContactErrors::default());
        self.has_tried_submit.set(false);
        self.status.set(Status::Editing);
    }
}

/// The icon of the send button, entering and leaving its place.
#[component]
fn GlyphRow(is_sending: bool, presence: PresenceRow, motion: PresenceMotion) -> Element {
    let presence = use_row_presence(presence, motion);
    let glyph = glyph_of(is_sending);
    rsx! {
        span {
            class: "flex",
            style: presence.style(),
            "data-ndekoui-pop": presence.pop_id(),
            "data-ndekoui-presence": presence.mark(),
            onmounted: move |event| presence.on_mounted(event),
            {glyph}
        }
    }
}

/// The confirmation, entering and leaving its place. It reads the values
/// once: they stay as sent while it leaves after Send another message.
#[component]
fn SentPanel(presence: PresenceRow, motion: PresenceMotion, form: ContactState) -> Element {
    let presence = use_row_presence(presence, motion);
    let sent_values = use_hook(|| form.values.peek().clone());
    let first_name = first_name_of(&sent_values.name);
    let reply_email = sent_values.email.trim();
    rsx! {
        div {
            role: "status",
            class: "flex flex-col items-start gap-4 py-6 sm:py-10",
            style: presence.style(),
            "data-ndekoui-pop": presence.pop_id(),
            "data-ndekoui-presence": presence.mark(),
            onmounted: move |event| presence.on_mounted(event),
            StatusOrb { tone: StatusOrbTone::Success }
            div { class: "flex flex-col gap-1.5",
                p { class: "text-lg font-semibold", "Message sent" }
                p { class: "text-muted-foreground max-w-md text-[13px] text-pretty",
                    "Thanks, {first_name}. Someone from the team replies to "
                    span { class: "text-foreground font-medium break-all", "{reply_email}" }
                    " within one working day."
                }
            }
            Button {
                variant: ButtonVariant::Outline,
                onclick: move |_| form.start_over(),
                "Send another message"
            }
        }
    }
}

/// The form, entering and leaving its place. While it sends, and while it
/// leaves once sent, its fields are read-only and its button shows the
/// spinner.
#[component]
fn FormPanel(
    presence: PresenceRow,
    motion: PresenceMotion,
    form: ContactState,
    message_id: String,
) -> Element {
    let presence = use_row_presence(presence, motion);
    let should_reduce_motion = use_prefers_reduced_motion();
    let reduce = should_reduce_motion();
    let icon_motion = icon_variants_of(reduce);
    let values = form.values.cloned();
    let errors = form.errors.cloned();
    let status = (form.status)();
    let is_busy = status != Status::Editing;
    let send_label = send_label_of(is_busy);
    let slide = use_layout_slide();
    // Measures the label before the swap below changes the page.
    slide.follow(send_label, &LABEL_TRANSITION, reduce);
    let glyphs = use_swap(&is_busy, |is_busy: &bool| *is_busy);
    let glyph_rows = glyphs.rows();
    let label_id = use_id();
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
    let described_by = described_by_of(&hint_id, &error_id, has_message_error);
    let label_for = message_id.clone();
    let submit = move |event: FormEvent| {
        event.prevent_default();
        form.submit(&message_id);
    };
    let change_team_size = move |value: Option<String>| {
        let next_value = value.unwrap_or_default();
        form.update_value(ContactField::TeamSize, next_value);
    };
    rsx! {
        form {
            novalidate: true,
            onsubmit: submit,
            class: "flex flex-col gap-5",
            style: presence.style(),
            "data-ndekoui-pop": presence.pop_id(),
            "data-ndekoui-presence": presence.mark(),
            onmounted: move |event| presence.on_mounted(event),
            div { class: "grid gap-5 sm:grid-cols-2",
                Field { invalid: has_name_error,
                    FieldLabel { "Name" }
                    Input {
                        name: "name",
                        autocomplete: "name",
                        placeholder: "Amara Okafor",
                        value: values.name,
                        on_value_change: move |text: String| form.update_value(ContactField::Name, text),
                        readonly: readonly_if(is_busy),
                    }
                    if has_name_error {
                        FieldError { matching: ErrorMatch::Always, "{name_error}" }
                    }
                }
                Field { invalid: has_email_error,
                    FieldLabel { "Work email" }
                    Input {
                        r#type: "email",
                        name: "email",
                        autocomplete: "email",
                        placeholder: "amara@company.com",
                        value: values.email,
                        on_value_change: move |text: String| form.update_value(ContactField::Email, text),
                        readonly: readonly_if(is_busy),
                    }
                    if has_email_error {
                        FieldError { matching: ErrorMatch::Always, "{email_error}" }
                    }
                }
                Field {
                    FieldLabel {
                        "Company"
                        span { class: "text-muted-foreground font-normal", "Optional" }
                    }
                    Input {
                        name: "company",
                        autocomplete: "organization",
                        placeholder: "Okafor Bakery",
                        value: values.company,
                        on_value_change: move |text: String| form.update_value(ContactField::Company, text),
                        readonly: readonly_if(is_busy),
                    }
                }
                Field { invalid: has_team_size_error,
                    FieldLabel { "Team size" }
                    Select {
                        items: team_size_items(),
                        value: selected_team_size,
                        on_value_change: change_team_size,
                        read_only: is_busy,
                        name: "teamSize",
                        SelectTrigger {
                            SelectValue { placeholder: "Pick a size" }
                        }
                        SelectContent {
                            for size in TEAM_SIZES.iter() {
                                SelectItem {
                                    key: "{size.value}",
                                    value: "{size.value}",
                                    "{size.label}"
                                }
                            }
                        }
                    }
                    if has_team_size_error {
                        FieldError { matching: ErrorMatch::Always, "{team_size_error}" }
                    }
                }
            }
            // The label points at the message's own id, as React's `htmlFor`.
            Field { invalid: has_message_error,
                label {
                    id: label_id,
                    r#for: label_for.clone(),
                    "data-slot": "field-label",
                    class: LABEL_RECIPE,
                    "data-invalid": invalid_mark_of(has_message_error),
                    "How can we help?"
                }
                Textarea {
                    id: label_for.clone(),
                    name: "message",
                    rows: "4",
                    maxlength: "{MESSAGE_MAX_LENGTH}",
                    placeholder: MESSAGE_PLACEHOLDER,
                    value: values.message,
                    on_value_change: move |text: String| form.update_value(ContactField::Message, text),
                    readonly: readonly_if(is_busy),
                    aria_invalid: "{has_message_error}",
                    aria_describedby: described_by,
                    class: "min-h-28",
                }
                if has_message_error {
                    FieldError { id: error_id, matching: ErrorMatch::Always, "{message_error}" }
                }
                FieldDescription { id: hint_id, class: "tabular-nums", "{message_count}" }
            }
            div { class: "flex flex-col-reverse gap-3 sm:flex-row sm:items-center sm:justify-between",
                p { class: "text-muted-foreground text-xs", "We only use these details to answer you" }
                Button {
                    r#type: "submit",
                    size: ButtonSize::Lg,
                    disabled: is_busy,
                    focusable_when_disabled: true,
                    class: "data-disabled:opacity-100",
                    for row in glyph_rows {
                        GlyphRow {
                            key: "{row.key}",
                            is_sending: row.item,
                            presence: row.presence,
                            motion: icon_motion,
                        }
                    }
                    span {
                        "data-ndekoui-slide-item": slide.mark(),
                        onmounted: move |event| slide.on_mounted(event),
                        "{send_label}"
                    }
                }
            }
        }
    }
}

/// The contact form: name, email, company, team size and a message, checked
/// when sent, the first field to fix taking the focus. Once sent, it gives
/// way to a confirmation that can start over.
#[component]
pub fn ContactForm() -> Element {
    let form = ContactState::use_new();
    let status = form.status;
    let should_reduce_motion = use_prefers_reduced_motion();
    let panel_motion = panel_variants_of(should_reduce_motion());
    let message_id = use_id();
    let is_sent = status() == Status::Sent;
    use_cleanup_effect(move || {
        let is_sending = status() == Status::Sending;
        if !is_sending {
            return;
        }
        let timer = start_timeout(move || mark_sent(status), SEND_DELAY_MS);
        on_cleanup(move || timer.clear());
    });
    let panels = use_swap(&is_sent, |is_sent: &bool| *is_sent);
    let panel_rows = panels.rows();
    rsx! {
        div { class: "bg-card hairline-ring ring-border dark:bg-foreground/[0.03] rounded-xl p-5 shadow-[0_1px_2px_rgb(0_0_0/0.04)] sm:p-7",
            AnimatedSize { content_class: "relative",
                for row in panel_rows {
                    if row.item {
                        SentPanel {
                            key: "{row.key}",
                            presence: row.presence,
                            motion: panel_motion,
                            form,
                        }
                    } else {
                        FormPanel {
                            key: "{row.key}",
                            presence: row.presence,
                            motion: panel_motion,
                            form,
                            message_id: message_id.clone(),
                        }
                    }
                }
            }
        }
    }
}
