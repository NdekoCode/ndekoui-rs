use leptos::ev;
use leptos::prelude::*;
use leptos::wasm_bindgen::JsCast;
use leptos::web_sys::{Element, HtmlElement};
use ndekoui_leptos::effect::start_timeout;
use ndekoui_leptos::icons::{LoaderCircleIcon, SendIcon};
use ndekoui_leptos::motion::{
    CubicBezier, PresenceMotion, PresenceRow, Target, Transition, use_layout_slide,
    use_row_presence, use_swap,
};
use ndekoui_leptos::number_format::{NumberFormat, NumberFormatOptions, NumberLocale};
use ndekoui_leptos::{use_id, use_prefers_reduced_motion};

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

fn glyph_of(is_sending: bool) -> AnyView {
    if is_sending {
        return view! { <LoaderCircleIcon class="animate-spin" /> }.into_any();
    }
    view! { <SendIcon /> }.into_any()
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

fn team_size_of(size: &'static TeamSize) -> impl IntoView + use<> {
    let value = size.value;
    let text = size.label;
    view! { <SelectItem value=value>{text}</SelectItem> }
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

/// Puts the focus on the control of `field` in `form_element`.
fn focus_field(form_element: Option<Element>, field: ContactField) {
    let Some(form_element) = form_element else {
        return;
    };
    let selector = selector_of(field);
    let found = form_element.query_selector(selector).ok().flatten();
    let target = found.and_then(|found| found.dyn_into::<HtmlElement>().ok());
    if let Some(target) = target {
        let _ = target.focus();
    }
}

/// What the form holds, shared by its two panels.
#[derive(Clone, Copy)]
struct ContactState {
    values: RwSignal<ContactValues>,
    errors: RwSignal<ContactErrors>,
    has_tried_submit: RwSignal<bool>,
    status: RwSignal<Status>,
}

impl ContactState {
    fn new() -> Self {
        Self {
            values: RwSignal::new(ContactValues::default()),
            errors: RwSignal::new(ContactErrors::default()),
            has_tried_submit: RwSignal::new(false),
            status: RwSignal::new(Status::Editing),
        }
    }

    /// Takes the new value of `field`, and checks the form again once a
    /// send was tried.
    fn update_value(self, field: ContactField, value: String) {
        let next_values = self
            .values
            .with_untracked(|values| values.with_value(field, value));
        self.values.set(next_values);
        let has_tried_submit = self.has_tried_submit.get_untracked();
        if !has_tried_submit {
            return;
        }
        let next_errors = self.values.with_untracked(errors_of);
        self.errors.set(next_errors);
    }

    /// Checks the form: the focus goes to the first field to fix, else the
    /// message leaves. A form already sending stays as it is.
    fn submit(self, form_element: Option<Element>) {
        let is_busy = self.status.get_untracked() != Status::Editing;
        if is_busy {
            return;
        }
        let next_errors = self.values.with_untracked(errors_of);
        let first_invalid_field = first_invalid_field_of(&next_errors);
        self.has_tried_submit.set(true);
        self.errors.set(next_errors);
        if let Some(field) = first_invalid_field {
            focus_field(form_element, field);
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

/// The icon of the send button, entering and leaving its place.
#[component]
fn GlyphRow(
    is_sending: bool,
    presence: PresenceRow,
    motion: Signal<PresenceMotion>,
) -> impl IntoView {
    let presence = use_row_presence(presence, motion);
    let glyph = glyph_of(is_sending);
    view! {
        <span class="flex" style=move || presence.style() node_ref=presence.node()>
            {glyph}
        </span>
    }
}

/// The confirmation, entering and leaving its place. It reads the values
/// once: they stay as sent while it leaves after Send another message.
#[component]
fn SentPanel(
    presence: PresenceRow,
    motion: Signal<PresenceMotion>,
    form: ContactState,
) -> impl IntoView {
    let presence = use_row_presence(presence, motion);
    let first_name = form
        .values
        .with_untracked(|values| first_name_of(&values.name).to_string());
    let reply_email = form
        .values
        .with_untracked(|values| values.email.trim().to_string());
    view! {
        <div
            role="status"
            class="flex flex-col items-start gap-4 py-6 sm:py-10"
            style=move || presence.style()
            node_ref=presence.node()
        >
            <StatusOrb tone=StatusOrbTone::Success />
            <div class="flex flex-col gap-1.5">
                <p class="text-lg font-semibold">"Message sent"</p>
                <p class="text-muted-foreground max-w-md text-[13px] text-pretty">
                    "Thanks, "
                    {first_name}
                    ". Someone from the team replies to "
                    <span class="text-foreground font-medium break-all">{reply_email}</span>
                    " within one working day."
                </p>
            </div>
            <Button variant=ButtonVariant::Outline on_click=move |_| form.start_over()>
                "Send another message"
            </Button>
        </div>
    }
}

/// The form, entering and leaving its place. While it sends, and while it
/// leaves once sent, its fields are read-only and its button shows the
/// spinner.
#[component]
fn FormPanel(
    presence: PresenceRow,
    motion: Signal<PresenceMotion>,
    form: ContactState,
    message_id: StoredValue<String>,
) -> impl IntoView {
    let presence = use_row_presence(presence, motion);
    let should_reduce_motion = use_prefers_reduced_motion();
    let icon_motion = Signal::derive(move || icon_variants_of(should_reduce_motion.get()));
    let values = form.values;
    let errors = form.errors;
    let status = form.status;
    let is_busy = Memo::new(move |_| status.get() != Status::Editing);
    let has_name_error = Memo::new(move |_| errors.with(|errors| errors.name.is_some()));
    let has_email_error = Memo::new(move |_| errors.with(|errors| errors.email.is_some()));
    let has_team_size_error = Memo::new(move |_| errors.with(|errors| errors.team_size.is_some()));
    let has_message_error = Memo::new(move |_| errors.with(|errors| errors.message.is_some()));
    let name_error = move || errors.with(|errors| errors.name.clone().unwrap_or_default());
    let email_error = move || errors.with(|errors| errors.email.clone().unwrap_or_default());
    let team_size_error =
        move || errors.with(|errors| errors.team_size.clone().unwrap_or_default());
    let message_error = move || errors.with(|errors| errors.message.clone().unwrap_or_default());
    let name_value = Signal::derive(move || values.with(|values| values.name.clone()));
    let email_value = Signal::derive(move || values.with(|values| values.email.clone()));
    let company_value = Signal::derive(move || values.with(|values| values.company.clone()));
    let message_value = Signal::derive(move || values.with(|values| values.message.clone()));
    let selected_team_size =
        Signal::derive(move || values.with(|values| selected_value_of(&values.team_size)));
    let message_count = move || values.with(|values| message_count_of(&values.message));
    let label_id = use_id();
    let message_field_id = message_id.get_value();
    let label_for = message_field_id.clone();
    let hint_id = format!("{message_field_id}-hint");
    let error_id = format!("{message_field_id}-error");
    let described_hint = hint_id.clone();
    let described_error = error_id.clone();
    let described_by =
        move || described_by_of(&described_hint, &described_error, has_message_error.get());
    // The error is built again each time it shows.
    let error_key = StoredValue::new(error_id);
    let slide = use_layout_slide();
    let drawn_busy = RwSignal::new(is_busy.get_untracked());
    // Effects run after mount, and never on the server. The label is
    // measured before the page shows the next state, then slides there.
    Effect::new(move |_| {
        let next = is_busy.get();
        let is_drawn = drawn_busy.get_untracked() == next;
        if is_drawn {
            return;
        }
        let reduce = should_reduce_motion.get_untracked();
        slide.slide_on_change(LABEL_TRANSITION, reduce);
        drawn_busy.set(next);
    });
    let glyphs = use_swap(
        Signal::derive(move || drawn_busy.get()),
        |is_busy: &bool| *is_busy,
    );
    let send_label = move || send_label_of(drawn_busy.get());
    let team_sizes = move || {
        let team_sizes = TEAM_SIZES.iter().map(team_size_of);
        team_sizes.collect_view()
    };
    let change_team_size = move |value: Option<String>| {
        // The select stays open to browse while the form sends, as React's
        // `readOnly` select does, but keeps its value.
        if is_busy.get_untracked() {
            return;
        }
        let next_value = value.unwrap_or_default();
        form.update_value(ContactField::TeamSize, next_value);
    };
    let submit = move |event: ev::SubmitEvent| {
        event.prevent_default();
        let target = event.target();
        let form_element = target.and_then(|target| target.dyn_into::<Element>().ok());
        form.submit(form_element);
    };
    view! {
        <form
            novalidate=true
            on:submit=submit
            class="flex flex-col gap-5"
            style=move || presence.style()
            node_ref=presence.node()
        >
            <div class="grid gap-5 sm:grid-cols-2">
                <Field invalid=has_name_error>
                    <FieldLabel>"Name"</FieldLabel>
                    <Input
                        attr:name="name"
                        attr:autocomplete="name"
                        attr:placeholder="Amara Okafor"
                        value=name_value
                        on_value_change=move |text: String| {
                            form.update_value(ContactField::Name, text)
                        }
                        attr:readonly=move || is_busy.get()
                    />
                    <Show when=move || has_name_error.get()>
                        <FieldError matching=ErrorMatch::Always>{name_error}</FieldError>
                    </Show>
                </Field>
                <Field invalid=has_email_error>
                    <FieldLabel>"Work email"</FieldLabel>
                    <Input
                        attr:r#type="email"
                        attr:name="email"
                        attr:autocomplete="email"
                        attr:placeholder="amara@company.com"
                        value=email_value
                        on_value_change=move |text: String| {
                            form.update_value(ContactField::Email, text)
                        }
                        attr:readonly=move || is_busy.get()
                    />
                    <Show when=move || has_email_error.get()>
                        <FieldError matching=ErrorMatch::Always>{email_error}</FieldError>
                    </Show>
                </Field>
                <Field>
                    <FieldLabel>
                        "Company"
                        <span class="text-muted-foreground font-normal">"Optional"</span>
                    </FieldLabel>
                    <Input
                        attr:name="company"
                        attr:autocomplete="organization"
                        attr:placeholder="Okafor Bakery"
                        value=company_value
                        on_value_change=move |text: String| {
                            form.update_value(ContactField::Company, text)
                        }
                        attr:readonly=move || is_busy.get()
                    />
                </Field>
                <Field invalid=has_team_size_error>
                    <FieldLabel>"Team size"</FieldLabel>
                    <Select
                        items=team_size_items()
                        value=selected_team_size
                        on_value_change=change_team_size
                        name="teamSize"
                    >
                        <SelectTrigger>
                            <SelectValue placeholder="Pick a size" />
                        </SelectTrigger>
                        <SelectContent>{team_sizes}</SelectContent>
                    </Select>
                    <Show when=move || has_team_size_error.get()>
                        <FieldError matching=ErrorMatch::Always>{team_size_error}</FieldError>
                    </Show>
                </Field>
            </div>
            // The label points at the message's own id, as React's `htmlFor`.
            <Field invalid=has_message_error>
                <label
                    id=label_id
                    r#for=label_for
                    data-slot="field-label"
                    class=LABEL_RECIPE
                    data-invalid=move || invalid_mark_of(has_message_error.get())
                >
                    "How can we help?"
                </label>
                <Textarea
                    value=message_value
                    on_value_change=move |text: String| {
                        form.update_value(ContactField::Message, text)
                    }
                    class="min-h-28"
                    attr:id=message_field_id
                    attr:name="message"
                    attr:rows="4"
                    attr:maxlength=MESSAGE_MAX_LENGTH.to_string()
                    attr:placeholder=MESSAGE_PLACEHOLDER
                    attr:readonly=move || is_busy.get()
                    attr:aria-invalid=move || has_message_error.get().to_string()
                    attr:aria-describedby=described_by
                />
                <Show when=move || has_message_error.get()>
                    <FieldError id=error_key.get_value() matching=ErrorMatch::Always>
                        {message_error}
                    </FieldError>
                </Show>
                <FieldDescription id=hint_id class="tabular-nums">
                    {message_count}
                </FieldDescription>
            </Field>
            <div class="flex flex-col-reverse gap-3 sm:flex-row sm:items-center sm:justify-between">
                <p class="text-muted-foreground text-xs">
                    "We only use these details to answer you"
                </p>
                <Button
                    r#type="submit"
                    size=ButtonSize::Lg
                    disabled=is_busy
                    focusable_when_disabled=true
                    class="data-disabled:opacity-100"
                >
                    <For each=move || glyphs.rows() key=|row| row.key let:row>
                        <GlyphRow is_sending=row.item presence=row.presence motion=icon_motion />
                    </For>
                    <span node_ref=slide.item()>{send_label}</span>
                </Button>
            </div>
        </form>
    }
    .into_any()
}

/// The form or the confirmation, as `is_sent` picks.
fn panel_of(
    is_sent: bool,
    presence: PresenceRow,
    motion: Signal<PresenceMotion>,
    form: ContactState,
    message_id: StoredValue<String>,
) -> AnyView {
    if is_sent {
        return view! { <SentPanel presence=presence motion=motion form=form /> }.into_any();
    }
    view! { <FormPanel presence=presence motion=motion form=form message_id=message_id /> }
        .into_any()
}

/// The contact form: name, email, company, team size and a message, checked
/// when sent, the first field to fix taking the focus. Once sent, it gives
/// way to a confirmation that can start over.
#[component]
pub fn ContactForm() -> impl IntoView {
    let form = ContactState::new();
    let status = form.status;
    let should_reduce_motion = use_prefers_reduced_motion();
    let panel_motion = Signal::derive(move || panel_variants_of(should_reduce_motion.get()));
    let message_id = StoredValue::new(use_id());
    let is_sending = Memo::new(move |_| status.get() == Status::Sending);
    let is_sent = Signal::derive(move || status.get() == Status::Sent);
    // Effects run after mount, and never on the server.
    Effect::new(move |_| {
        if !is_sending.get() {
            return;
        }
        let timer = start_timeout(move || status.set(Status::Sent), SEND_DELAY_MS);
        on_cleanup(move || timer.clear());
    });
    let panels = use_swap(is_sent, |is_sent: &bool| *is_sent);
    view! {
        <div class="bg-card hairline-ring ring-border dark:bg-foreground/[0.03] rounded-xl p-5 shadow-[0_1px_2px_rgb(0_0_0/0.04)] sm:p-7">
            <AnimatedSize content_class="relative">
                <For each=move || panels.rows() key=|row| row.key let:row>
                    {panel_of(row.item, row.presence, panel_motion, form, message_id)}
                </For>
            </AnimatedSize>
        </div>
    }
}
