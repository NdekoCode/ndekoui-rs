use std::collections::HashMap;

use leptos::ev;
use leptos::html::{Div, Ul};
use leptos::prelude::*;
use leptos::wasm_bindgen::JsCast;
use leptos::web_sys::{HtmlElement, HtmlUListElement};
use ndekoui_leptos::icons::{FileTextIcon, SearchIcon, XIcon};
use ndekoui_leptos::motion::{
    CubicBezier, PresenceMode, PresenceMotion, PresenceRow, Target, Transition, TravelGroup,
    use_presence_list, use_row_presence, use_travel, use_travel_group,
};
use ndekoui_leptos::{cn, use_id, use_prefers_reduced_motion};

use super::parts::marked::{Marked, includes_query};
use crate::components::core::motion_number::MotionNumber;
use crate::components::core::word_roll::{WordRoll, WordRollWord};
use crate::components::hooks::use_autoplay::{AutoplayOptions, AutoplayStep, use_autoplay};
use crate::components::hooks::use_kept_height::use_kept_height;
use crate::components::hooks::use_timeouts::use_timeouts;
use crate::components::lib::demonstration::{
    PRESS_LEAD_MS, hold, key_delay_of, prefixes_of, pressed_solid_of, spoken_unless, use_press,
};
use crate::components::lib::motion_presets::spring_of;
use crate::components::lib::recipes::ControlSize;
use crate::components::lib::words::count_of;
use crate::components::ui::animated_size::AnimatedSize;
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::components::ui::copy_button::CopyButton;
use crate::components::ui::input::Input;
use crate::components::ui::live_region::LiveRegion;
use crate::components::ui::morph_button::{MorphButton, MorphLabels, MorphState};
use crate::components::ui::select::{
    ItemLabel, Select, SelectContent, SelectItem, SelectTrigger, SelectValue,
};

const MORPH_HOLD_MS: u64 = 650;

const DONE_HOLD_MS: u64 = 1500;

const PRESS_LEAD: f64 = PRESS_LEAD_MS as f64;

const INLINE_FOCUS: &str = "outline-none focus-visible:ring-[3px] focus-visible:ring-ring/25";

const INLINE_FIELD: &str = "placeholder:text-muted-foreground/80 col-start-1 row-start-1 h-6 w-full min-w-0 rounded-md px-1.5 text-[13px] transition-[background-color,box-shadow] duration-150";

const INLINE_CHOICE: &str =
    "inline-flex h-6 w-auto gap-1 px-1.5 align-baseline text-[13px] shadow-none md:text-[13px]";

const LIST_BUTTON: &str = "focus-visible:ring-ring/25 relative flex w-full cursor-pointer items-center gap-2.5 rounded-md px-2 py-2 text-start outline-none focus-visible:ring-[3px]";

const HIGHLIGHT: &str =
    "bg-foreground/[0.05] dark:bg-foreground/[0.07] absolute inset-0 rounded-md";

/// The editor of a template fades in when another template opens, on the
/// ease a tween takes by default.
const EDITOR_ARRIVAL: Transition = Transition::tween(0.2, CubicBezier::new(0.42, 0.0, 0.58, 1.0));

#[derive(Clone, Copy, PartialEq)]
enum FieldKind {
    Text,
    Choice(&'static [&'static str]),
    /// Words around the field leave the prompt with it while it is empty.
    Optional {
        before: &'static str,
        after: &'static str,
    },
}

#[derive(Clone, Copy, PartialEq)]
struct TemplateField {
    id: &'static str,
    label: &'static str,
    kind: FieldKind,
}

#[derive(Clone, Copy, PartialEq)]
enum TemplatePart {
    Text(&'static str),
    Field(TemplateField),
}

#[derive(Clone, Copy, PartialEq)]
struct PromptTemplate {
    id: &'static str,
    title: &'static str,
    parts: &'static [TemplatePart],
}

type TemplateValues = HashMap<&'static str, String>;

const fn text(value: &'static str) -> TemplatePart {
    TemplatePart::Text(value)
}

const fn blank(id: &'static str, label: &'static str) -> TemplatePart {
    let kind = FieldKind::Text;
    TemplatePart::Field(TemplateField { id, label, kind })
}

const fn one_of(
    id: &'static str,
    label: &'static str,
    options: &'static [&'static str],
) -> TemplatePart {
    let kind = FieldKind::Choice(options);
    TemplatePart::Field(TemplateField { id, label, kind })
}

const fn maybe(
    id: &'static str,
    label: &'static str,
    before: &'static str,
    after: &'static str,
) -> TemplatePart {
    let kind = FieldKind::Optional { before, after };
    TemplatePart::Field(TemplateField { id, label, kind })
}

const TEMPLATES: [PromptTemplate; 5] = [
    PromptTemplate {
        id: "follow-up",
        title: "Follow-up email",
        parts: &[
            text("Write a "),
            one_of("tone", "tone", &["friendly", "formal", "short"]),
            text(" follow-up to "),
            blank("customer", "the customer"),
            text(" about "),
            blank("topic", "the topic"),
            text("."),
            maybe("detail", "a detail", " Mention ", "."),
        ],
    },
    PromptTemplate {
        id: "summary",
        title: "Summarize a document",
        parts: &[
            text("Summarize "),
            blank("document", "the document"),
            text(" for "),
            one_of(
                "audience",
                "reader",
                &["the team", "a customer", "an executive"],
            ),
            text(" in "),
            one_of("length", "length", &["3", "5", "10"]),
            text(" bullet points."),
            maybe("focus", "a topic", " Focus on ", "."),
        ],
    },
    PromptTemplate {
        id: "triage",
        title: "Triage a bug report",
        parts: &[
            text("Read the bug report from "),
            blank("reporter", "the reporter"),
            text(" and rate it "),
            one_of(
                "severity",
                "severity",
                &["low", "medium", "high", "critical"],
            ),
            text("."),
            maybe("next", "a next step", " Suggest ", "."),
        ],
    },
    PromptTemplate {
        id: "agenda",
        title: "Meeting agenda",
        parts: &[
            text("Draft a "),
            one_of(
                "duration",
                "length",
                &["15 minute", "30 minute", "one hour"],
            ),
            text(" agenda for "),
            blank("meeting", "the meeting"),
            text(" with "),
            blank("people", "the attendees"),
            text("."),
            maybe("time", "a topic", " Leave time for ", "."),
        ],
    },
    PromptTemplate {
        id: "release",
        title: "Release notes",
        parts: &[
            text("Turn the changes in "),
            blank("version", "the version"),
            text(" into release notes for "),
            one_of(
                "readers",
                "reader",
                &["customers", "the support team", "developers"],
            ),
            text("."),
        ],
    },
];

/// A blank of the demonstration: a text is typed key by key, a choice is
/// picked at once.
struct DemoBlank {
    field_id: &'static str,
    value: &'static str,
    is_typed: bool,
}

struct DemoFill {
    template_id: &'static str,
    blanks: [DemoBlank; 3],
}

/// A round opens one of these templates and fills its blanks, a different
/// one each time.
const DEMO_FILLS: [DemoFill; 2] = [
    DemoFill {
        template_id: "triage",
        blanks: [
            DemoBlank {
                field_id: "reporter",
                value: "Mina Okafor",
                is_typed: true,
            },
            DemoBlank {
                field_id: "severity",
                value: "high",
                is_typed: false,
            },
            DemoBlank {
                field_id: "next",
                value: "a rollback plan",
                is_typed: true,
            },
        ],
    },
    DemoFill {
        template_id: "agenda",
        blanks: [
            DemoBlank {
                field_id: "duration",
                value: "30 minute",
                is_typed: false,
            },
            DemoBlank {
                field_id: "meeting",
                value: "the launch review",
                is_typed: true,
            },
            DemoBlank {
                field_id: "people",
                value: "Priya and Jonas",
                is_typed: true,
            },
        ],
    },
];

fn seed_values() -> HashMap<&'static str, TemplateValues> {
    let follow_up = HashMap::from([
        ("tone", "friendly".to_string()),
        ("customer", "Dana Ruiz".to_string()),
    ]);
    let summary = HashMap::from([
        ("document", "the Q3 vendor review".to_string()),
        ("audience", "an executive".to_string()),
    ]);
    HashMap::from([("follow-up", follow_up), ("summary", summary)])
}

#[derive(Clone, Copy)]
struct EditorActions {
    press: Callback<()>,
    use_prompt: Callback<()>,
}

/// Presses and sends from outside, for a demonstration.
#[derive(Clone, Copy)]
struct TemplateEditorHandle {
    actions: StoredValue<Option<EditorActions>>,
}

impl Default for TemplateEditorHandle {
    fn default() -> Self {
        Self {
            actions: StoredValue::new(None),
        }
    }
}

impl TemplateEditorHandle {
    fn press(&self) {
        let Some(actions) = self.actions.get_value() else {
            return;
        };
        actions.press.run(());
    }

    fn use_prompt(&self) {
        let Some(actions) = self.actions.get_value() else {
            return;
        };
        actions.use_prompt.run(());
    }
}

#[derive(Clone, Copy)]
struct TemplatesActions {
    activate: Callback<&'static str>,
    fill: Callback<(&'static str, String)>,
    reset: Callback<()>,
}

/// Runs what the list and the editor do, for a demonstration.
#[derive(Clone, Copy)]
struct PromptTemplatesHandle {
    actions: StoredValue<Option<TemplatesActions>>,
    editor: TemplateEditorHandle,
}

impl Default for PromptTemplatesHandle {
    fn default() -> Self {
        Self {
            actions: StoredValue::new(None),
            editor: TemplateEditorHandle::default(),
        }
    }
}

impl PromptTemplatesHandle {
    fn act(&self, run: impl FnOnce(TemplatesActions)) {
        let Some(actions) = self.actions.get_value() else {
            return;
        };
        run(actions);
    }
}

fn template_of(id: &str) -> Option<PromptTemplate> {
    let mut found = TEMPLATES.iter().filter(|template| template.id == id);
    found.next().copied()
}

fn fields_of(template: &PromptTemplate) -> Vec<TemplateField> {
    let mut fields = Vec::new();
    for part in template.parts {
        if let TemplatePart::Field(field) = part {
            fields.push(*field);
        }
    }
    fields
}

fn raw_value_of(values: &TemplateValues, field_id: &str) -> String {
    let found = values.get(field_id);
    found.cloned().unwrap_or_default()
}

fn value_of(values: &TemplateValues, field: &TemplateField) -> String {
    let value = raw_value_of(values, field.id);
    value.trim().to_string()
}

fn is_filled(values: &TemplateValues, field: &TemplateField) -> bool {
    !value_of(values, field).is_empty()
}

fn is_required(field: &TemplateField) -> bool {
    let is_optional = matches!(field.kind, FieldKind::Optional { .. });
    !is_optional
}

fn is_missing(values: &TemplateValues, field: &TemplateField) -> bool {
    let is_empty = !is_filled(values, field);
    is_required(field) && is_empty
}

fn missing_field_of(template: &PromptTemplate, values: &TemplateValues) -> Option<TemplateField> {
    let fields = fields_of(template);
    let mut missing = fields.into_iter().filter(|field| is_missing(values, field));
    missing.next()
}

fn filled_count_of(template: &PromptTemplate, values: &TemplateValues) -> usize {
    let fields = fields_of(template);
    let filled = fields.iter().filter(|field| is_filled(values, field));
    filled.count()
}

/// The prompt as it will be sent: values in place, an empty optional field
/// leaves with its words.
fn final_prompt_of(template: &PromptTemplate, values: &TemplateValues) -> String {
    let mut pieces = String::new();
    for part in template.parts {
        let field = match part {
            TemplatePart::Text(words) => {
                pieces.push_str(words);
                continue;
            }
            TemplatePart::Field(field) => field,
        };
        let value = value_of(values, field);
        let is_empty = value.is_empty();
        if let FieldKind::Optional { before, after } = field.kind {
            if !is_empty {
                pieces.push_str(&format!("{before}{value}{after}"));
            }
            continue;
        }
        if is_empty {
            pieces.push_str(&format!("[{}]", field.label));
            continue;
        }
        pieces.push_str(&value);
    }
    pieces
}

/// About four characters a token: an estimate, shown as one.
fn token_estimate_of(prompt: &str) -> usize {
    let length = prompt.encode_utf16().count();
    length.div_ceil(4)
}

fn search_text_of(template: &PromptTemplate) -> String {
    let mut words = vec![template.title];
    for part in template.parts {
        match part {
            TemplatePart::Text(text) => words.push(text),
            TemplatePart::Field(field) => words.push(field.label),
        }
    }
    words.join(" ")
}

fn action_label_of(missing: Option<TemplateField>) -> String {
    let Some(missing) = missing else {
        return "Use prompt".to_string();
    };
    if let FieldKind::Choice(_) = missing.kind {
        return format!("Pick a {}", missing.label);
    }
    format!("Add {}", missing.label)
}

fn field_tone_of(field: &TemplateField, is_empty: bool) -> &'static str {
    let is_optional = matches!(field.kind, FieldKind::Optional { .. });
    let is_open_slot = is_optional && is_empty;
    if is_open_slot {
        return "hairline-border border-dashed border-foreground/30 bg-transparent";
    }
    if is_empty {
        return "bg-card hairline-ring ring-foreground/15 dark:bg-foreground/[0.04]";
    }
    "bg-primary/[0.08] hairline-ring ring-primary/25"
}

fn sizer_text_of(value: &str, label: &str) -> String {
    if value.is_empty() {
        return label.to_string();
    }
    value.to_string()
}

fn label_of(field: &TemplateField) -> String {
    if let FieldKind::Optional { .. } = field.kind {
        return format!("{}, optional", field.label);
    }
    field.label.to_string()
}

fn select_value_of(value: &str) -> Option<String> {
    if value.is_empty() {
        return None;
    }
    Some(value.to_string())
}

fn items_of(options: &[&str]) -> Vec<ItemLabel> {
    let items = options.iter().map(|option| ItemLabel {
        value: option.to_string(),
        label: option.to_string(),
    });
    items.collect()
}

fn list_tone_of(is_active: bool) -> &'static str {
    if is_active {
        return "text-foreground";
    }
    "text-muted-foreground hover:text-foreground"
}

fn step_of(key: &str) -> isize {
    if key == "ArrowDown" {
        return 1;
    }
    if key == "ArrowUp" {
        return -1;
    }
    0
}

fn current_of(is_active: bool) -> Option<&'static str> {
    if is_active {
        return Some("true");
    }
    None
}

fn matches_template(template: &PromptTemplate, query: &str) -> bool {
    let searched = search_text_of(template);
    includes_query(&searched, query)
}

fn matching_of(query: &str) -> Vec<PromptTemplate> {
    let found = TEMPLATES
        .iter()
        .filter(|template| matches_template(template, query));
    found.copied().collect()
}

fn values_for(all: &HashMap<&'static str, TemplateValues>, template_id: &str) -> TemplateValues {
    let found = all.get(template_id);
    found.cloned().unwrap_or_default()
}

fn tokens_of(prompt: &str) -> f64 {
    let tokens = token_estimate_of(prompt);
    number_of(tokens)
}

/// One tab stop for the list: the active template, or the first one when
/// the active one is filtered out.
fn tab_stop_of(active_id: &str, matching: &[PromptTemplate]) -> Option<&'static str> {
    let mut shown = matching.iter().filter(|template| template.id == active_id);
    if let Some(active) = shown.next() {
        return Some(active.id);
    }
    matching.first().map(|template| template.id)
}

fn tab_index_of(template_id: &str, tab_stop_id: Option<&str>) -> i32 {
    if Some(template_id) == tab_stop_id {
        return 0;
    }
    -1
}

fn moved_index_of(index: usize, step: isize, count: usize) -> usize {
    let last = count.saturating_sub(1);
    let moved = index.saturating_add_signed(step);
    moved.min(last)
}

fn number_of(count: usize) -> f64 {
    count as f64
}

fn editor_motion() -> PresenceMotion {
    let shown = Target {
        opacity: Some(1.0),
        ..Target::NONE
    };
    PresenceMotion {
        initial: Target {
            opacity: Some(0.0),
            ..Target::NONE
        },
        animate: shown,
        exit: shown,
        transition: EDITOR_ARRIVAL,
        delay: 0.0,
        exit_transition: Transition::Instant,
        exit_delay: 0.0,
    }
}

fn focus_template(list: Option<HtmlUListElement>, id: &'static str) {
    let Some(list) = list else {
        return;
    };
    let selector = format!("[data-template=\"{id}\"]");
    request_animation_frame(move || {
        let found = list.query_selector(&selector).ok().flatten();
        let Some(found) = found else {
            return;
        };
        let Ok(button) = found.dyn_into::<HtmlElement>() else {
            return;
        };
        let _ = button.focus();
    });
}

/// A blank written in the sentence, as wide as its text.
#[component]
fn InlineText(
    field: TemplateField,
    #[prop(into)] value: Signal<String>,
    on_change: Callback<String>,
) -> impl IntoView {
    let sizer = move || value.with(|typed| sizer_text_of(typed, field.label));
    let classes = move || {
        let is_empty = value.with(|typed| typed.trim().is_empty());
        cn(&[INLINE_FIELD, INLINE_FOCUS, field_tone_of(&field, is_empty)])
    };
    view! {
        <span class="inline-grid max-w-full align-baseline">
            <span
                aria-hidden="true"
                class="invisible col-start-1 row-start-1 truncate px-1.5 text-[13px] whitespace-pre"
            >
                {sizer}
            </span>
            <input
                value=value.get_untracked()
                prop:value=move || value.get()
                on:input=move |event| on_change.run(event_target_value(&event))
                placeholder=field.label
                aria-label=label_of(&field)
                class=classes
            />
        </span>
    }
}

/// A choice picked in the sentence.
#[component]
fn InlineChoice(
    field: TemplateField,
    options: &'static [&'static str],
    #[prop(into)] value: Signal<String>,
    on_change: Callback<String>,
) -> impl IntoView {
    let selected = Signal::derive(move || value.with(|picked| select_value_of(picked)));
    let classes = Signal::derive(move || {
        let is_empty = value.with(String::is_empty);
        cn(&[INLINE_CHOICE, field_tone_of(&field, is_empty)])
    });
    let change = Callback::new(move |next: Option<String>| {
        let Some(next) = next else {
            return;
        };
        on_change.run(next);
    });
    let options_view = move || {
        let items = options.iter().map(|option| {
            view! { <SelectItem value=option.to_string()>{option.to_string()}</SelectItem> }
        });
        items.collect_view()
    };
    view! {
        <Select items=items_of(options) value=selected on_value_change=change>
            <SelectTrigger size=ControlSize::Sm attr:aria-label=field.label class=classes>
                <SelectValue placeholder=field.label />
            </SelectTrigger>
            <SelectContent>{options_view}</SelectContent>
        </Select>
    }
}

/// The template as a sentence, its blanks and choices written in place.
#[component]
fn TemplateSentence(
    template: PromptTemplate,
    #[prop(into)] values: Signal<TemplateValues>,
    on_value_change: Callback<(&'static str, String)>,
) -> impl IntoView {
    let parts = template.parts.iter().map(move |part| {
        let field = match part {
            TemplatePart::Text(words) => return view! { <span>{*words}</span> }.into_any(),
            TemplatePart::Field(field) => *field,
        };
        let value = Signal::derive(move || values.with(|current| raw_value_of(current, field.id)));
        let change = Callback::new(move |next: String| on_value_change.run((field.id, next)));
        match field.kind {
            FieldKind::Choice(options) => {
                view! { <InlineChoice field=field options=options value=value on_change=change /> }
                    .into_any()
            }
            FieldKind::Optional { before, after } => view! {
                <span>
                    <span class="text-muted-foreground">{before}</span>
                    <InlineText field=field value=value on_change=change />
                    <span class="text-muted-foreground">{after}</span>
                </span>
            }
            .into_any(),
            FieldKind::Text => {
                view! { <InlineText field=field value=value on_change=change /> }.into_any()
            }
        }
    });
    let parts = parts.collect_view();
    view! { <div class="text-[15px] leading-9 text-pretty">{parts}</div> }
}

/// One piece of the prompt as it will be sent.
fn preview_part_of(part: &TemplatePart, values: &TemplateValues) -> Option<AnyView> {
    let field = match part {
        TemplatePart::Text(words) => return Some(view! { <span>{*words}</span> }.into_any()),
        TemplatePart::Field(field) => field,
    };
    let value = value_of(values, field);
    let is_empty = value.is_empty();
    if let FieldKind::Optional { before, after } = field.kind {
        if is_empty {
            return None;
        }
        let shown = view! {
            <span>{before}<span class="text-primary-ink">{value}</span>{after}</span>
        };
        return Some(shown.into_any());
    }
    if is_empty {
        let marked_label = format!("[{}]", field.label);
        let missing = view! {
            <span class="bg-warning/15 text-warning-foreground rounded-[3px] px-0.5">
                {marked_label}
            </span>
        };
        return Some(missing.into_any());
    }
    Some(view! { <span class="text-primary-ink">{value}</span> }.into_any())
}

/// The prompt as it will be sent, the missing blanks marked.
#[component]
fn PreviewText(
    template: PromptTemplate,
    #[prop(into)] values: Signal<TemplateValues>,
) -> impl IntoView {
    let parts = move || {
        values.with(|current| {
            let pieces = template
                .parts
                .iter()
                .filter_map(|part| preview_part_of(part, current));
            pieces.collect_view()
        })
    };
    view! { <p class="text-[13px] leading-6 text-pretty whitespace-pre-wrap">{parts}</p> }
}

/// A template's sentence, its preview and the button that places it in the
/// composer once every blank it needs is filled.
#[component]
fn TemplateEditor(
    template: PromptTemplate,
    #[prop(into)] values: Signal<TemplateValues>,
    on_value_change: Callback<(&'static str, String)>,
    on_use: Callback<String>,
    handle: TemplateEditorHandle,
) -> impl IntoView {
    let send_state = RwSignal::new(MorphState::Idle);
    let timeouts = use_timeouts();
    let (pressed, press) = use_press::<&'static str>();
    let field_count = fields_of(&template).len();
    let filled_count =
        Memo::new(move |_| values.with(|current| filled_count_of(&template, current)));
    let missing = Memo::new(move |_| values.with(|current| missing_field_of(&template, current)));
    let is_ready = Memo::new(move |_| missing.with(Option::is_none));
    let prompt = Memo::new(move |_| values.with(|current| final_prompt_of(&template, current)));
    let tokens = Signal::derive(move || prompt.with(|text| tokens_of(text)));
    let filled_number = Signal::derive(move || number_of(filled_count.get()));
    let filled_words = Signal::derive(move || {
        let count = filled_count.get();
        let total = field_count.to_string();
        let filled = WordRollWord::node("filled", count.to_string(), move || {
            view! { <MotionNumber value=filled_number /> }
        });
        vec![filled, "of".into(), total.into(), "filled".into()]
    });
    let labels = Signal::derive(move || MorphLabels {
        idle: action_label_of(missing.get()),
        busy: "Sending".to_string(),
        done: "In the composer".to_string(),
    });
    let use_prompt = move || {
        if !is_ready.get_untracked() {
            return;
        }
        send_state.set(MorphState::Busy);
        let sent = prompt.get_untracked();
        timeouts.schedule(
            move || {
                send_state.set(MorphState::Done);
                on_use.run(sent);
            },
            MORPH_HOLD_MS,
        );
        timeouts.schedule(
            move || send_state.set(MorphState::Idle),
            MORPH_HOLD_MS + DONE_HOLD_MS,
        );
    };
    handle.actions.set_value(Some(EditorActions {
        press: Callback::new(move |()| press.run("use")),
        use_prompt: Callback::new(move |()| use_prompt()),
    }));
    let cannot_use = Signal::derive(move || !is_ready.get());
    let send_class = Signal::derive(move || {
        let is_pressed = pressed.get() == Some("use");
        pressed_solid_of(is_pressed).to_string()
    });
    let copied_text = Signal::derive(move || prompt.get());

    view! {
        <div class="flex min-w-0 flex-col gap-4">
            <div class="flex flex-col gap-1">
                <div class="flex items-baseline justify-between gap-3">
                    <h3 class="text-sm font-medium">{template.title}</h3>
                    <p class="text-muted-foreground shrink-0 text-xs">
                        <WordRoll words=filled_words value=filled_number />
                    </p>
                </div>
                <TemplateSentence template=template values=values on_value_change=on_value_change />
            </div>
            <div class="bg-foreground/[0.03] dark:bg-foreground/[0.05] flex flex-col gap-3 rounded-lg p-3">
                <div class="flex items-center justify-between gap-2">
                    <p class="text-muted-foreground text-xs">"Preview"</p>
                    <p class="text-muted-foreground text-xs">
                        "about " <MotionNumber value=tokens /> " tokens"
                    </p>
                </div>
                <AnimatedSize>
                    <PreviewText template=template values=values />
                </AnimatedSize>
                <div class="flex flex-wrap items-center justify-end gap-2">
                    <CopyButton text=copied_text label="Copy the prompt" class="size-8" />
                    <MorphButton
                        r#type="button"
                        size=ButtonSize::Sm
                        state=send_state
                        labels=labels
                        disabled=cannot_use
                        on_click=Callback::new(move |_| use_prompt())
                        class=send_class
                    />
                </div>
            </div>
        </div>
    }
}

/// The highlight under the open template, gliding from the one opened
/// before.
#[component]
fn Highlight(travel: TravelGroup, #[prop(into)] transition: Signal<Transition>) -> impl IntoView {
    let mark = use_travel(travel, transition);
    view! { <span node_ref=mark.node() aria-hidden="true" class=HIGHLIGHT></span> }
}

/// The templates that match the search, the open one highlighted.
#[component]
fn TemplateList(active_id: RwSignal<&'static str>, query: RwSignal<String>) -> impl IntoView {
    let list = NodeRef::<Ul>::new();
    let highlight = use_travel_group();
    let search_id = use_id();
    let should_reduce_motion = use_prefers_reduced_motion();
    let spring = Signal::derive(move || spring_of(should_reduce_motion.get()));
    let matching = Memo::new(move |_| query.with(|typed| matching_of(typed)));
    let is_empty = move || matching.with(Vec::is_empty);
    let trimmed = move || query.with(|typed| typed.trim().to_string());
    let tab_stop_id = Memo::new(move |_| {
        let active = active_id.get();
        matching.with(|shown| tab_stop_of(active, shown))
    });
    let move_from_keys = move |event: ev::KeyboardEvent| {
        let step = step_of(&event.key());
        if step == 0 {
            return;
        }
        event.prevent_default();
        let shown = matching.get_untracked();
        let active = active_id.get_untracked();
        let index = shown
            .iter()
            .position(|template| template.id == active)
            .unwrap_or_default();
        let next_index = moved_index_of(index, step, shown.len());
        let Some(next) = shown.get(next_index) else {
            return;
        };
        active_id.set(next.id);
        focus_template(list.get_untracked(), next.id);
    };
    let typed_query = Signal::derive(move || query.get());
    let label_for = search_id.clone();
    let row = move |template: PromptTemplate| {
        let is_active = move || active_id.get() == template.id;
        let classes = move || cn(&[LIST_BUTTON, list_tone_of(is_active())]);
        let tab_index = move || tab_index_of(template.id, tab_stop_id.get());
        let field_count = fields_of(&template).len();
        view! {
            <li>
                <button
                    type="button"
                    data-template=template.id
                    aria-current=move || current_of(is_active())
                    tabindex=tab_index
                    on:click=move |_| active_id.set(template.id)
                    on:keydown=move_from_keys
                    class=classes
                >
                    <Show when=is_active>
                        <Highlight travel=highlight transition=spring />
                    </Show>
                    <FileTextIcon class="relative size-4 shrink-0" />
                    <span class="relative min-w-0 flex-1">
                        <span class="block truncate text-[13px] font-medium">
                            <Marked text=template.title query=typed_query />
                        </span>
                        <span class="text-muted-foreground block text-xs">
                            {count_of(field_count, "field", None)}
                        </span>
                    </span>
                </button>
            </li>
        }
    };
    view! {
        <div class="flex min-w-0 flex-col gap-2">
            <div class="relative">
                <label for=label_for class="sr-only">
                    "Search templates"
                </label>
                <SearchIcon class="text-muted-foreground pointer-events-none absolute start-2.5 top-1/2 size-4 -translate-y-1/2" />
                <Input
                    id=search_id
                    attr:r#type="search"
                    value=typed_query
                    on_value_change=Callback::new(move |typed: String| query.set(typed))
                    attr:placeholder="Search templates"
                    class="ps-8"
                />
            </div>
            <ul node_ref=list aria-label="Templates" class="flex flex-col">
                <For each=move || matching.get() key=|template| template.id children=row />
            </ul>
            <Show when=is_empty>
                <div class="bg-foreground/[0.03] dark:bg-foreground/[0.05] flex flex-col items-center gap-2 rounded-lg px-3 py-5 text-center">
                    <p class="text-muted-foreground text-[13px]">"No template matches “" {trimmed} "”"</p>
                    <Button
                        r#type="button"
                        variant=ButtonVariant::Outline
                        size=ButtonSize::Sm
                        on_click=Callback::new(move |_| query.set(String::new()))
                    >
                        <XIcon />
                        "Clear the search"
                    </Button>
                </div>
            </Show>
        </div>
    }
}

/// The open template's editor, fading in when another one opens.
#[component]
fn EditorSlot(
    template_id: &'static str,
    presence: PresenceRow,
    values: RwSignal<HashMap<&'static str, TemplateValues>>,
    on_value_change: Callback<(&'static str, String)>,
    on_use: Callback<String>,
    handle: TemplateEditorHandle,
) -> impl IntoView {
    let motion = Signal::derive(editor_motion);
    let presence = use_row_presence(presence, motion);
    let template_values = Signal::derive(move || values.with(|all| values_for(all, template_id)));
    let editor = template_of(template_id).map(|template| {
        view! {
            <TemplateEditor
                template=template
                values=template_values
                on_value_change=on_value_change
                on_use=on_use
                handle=handle
            />
        }
    });
    view! {
        <div class="min-w-0" style=move || presence.style() node_ref=presence.node()>
            {editor}
        </div>
    }
}

/// A list of prompt templates beside the editor of the open one.
#[component]
fn PromptTemplates(handle: PromptTemplatesHandle, on_use: Callback<String>) -> impl IntoView {
    let first_id = TEMPLATES[0].id;
    let active_id = RwSignal::new(first_id);
    let query = RwSignal::new(String::new());
    let values = RwSignal::new(seed_values());
    let change_value = Callback::new(move |(field_id, value): (&'static str, String)| {
        let template_id = active_id.get_untracked();
        values.update(|all| {
            let for_template = all.entry(template_id).or_default();
            for_template.insert(field_id, value);
        });
    });
    let reset = move || {
        active_id.set(first_id);
        query.set(String::new());
        values.set(seed_values());
    };
    handle.actions.set_value(Some(TemplatesActions {
        activate: Callback::new(move |id: &'static str| active_id.set(id)),
        fill: change_value,
        reset: Callback::new(move |()| reset()),
    }));
    let shown = Signal::derive(move || vec![active_id.get()]);
    let editors = use_presence_list(shown, |id: &&'static str| *id, PresenceMode::Sync);
    view! {
        <div class="@container bg-card hairline-ring ring-border rounded-xl p-4 shadow-[0_1px_2px_rgb(0_0_0/0.04)]">
            <div class="grid gap-4 @xl:grid-cols-[13rem_minmax(0,1fr)] @xl:gap-5">
                <TemplateList active_id=active_id query=query />
                <For each=move || editors.rows() key=|row| row.key let:row>
                    <EditorSlot
                        template_id=row.item
                        presence=row.presence
                        values=values
                        on_value_change=change_value
                        on_use=on_use
                        handle=handle.editor
                    />
                </For>
            </div>
        </div>
    }
}

fn steps_of_blank(blank: &DemoBlank, templates: PromptTemplatesHandle) -> Vec<AutoplayStep> {
    let field_id = blank.field_id;
    if !blank.is_typed {
        let value = blank.value.to_string();
        let pick = move || templates.act(|actions| actions.fill.run((field_id, value.clone())));
        return vec![AutoplayStep::new(800.0, pick)];
    }
    let prefixes = prefixes_of(blank.value);
    let typed = prefixes.into_iter().enumerate();
    let steps = typed.map(|(index, prefix)| {
        let after = key_delay_of(index, 800, 55) as f64;
        AutoplayStep::new(after, move || {
            templates.act(|actions| actions.fill.run((field_id, prefix.clone())))
        })
    });
    steps.collect()
}

fn steps_of_round(round: usize, templates: PromptTemplatesHandle) -> Vec<AutoplayStep> {
    let fill = &DEMO_FILLS[round % DEMO_FILLS.len()];
    let template_id = fill.template_id;
    let mut steps = vec![AutoplayStep::new(1600.0, move || {
        templates.act(|actions| actions.activate.run(template_id));
    })];
    for blank in &fill.blanks {
        steps.extend(steps_of_blank(blank, templates));
    }
    let finish = (MORPH_HOLD_MS + DONE_HOLD_MS + 300) as f64;
    steps.extend([
        AutoplayStep::new(900.0, move || templates.editor.press()),
        AutoplayStep::new(PRESS_LEAD, move || templates.editor.use_prompt()),
        AutoplayStep::new(finish, hold),
    ]);
    steps
}

/// Prompt templates with blanks written in the sentence itself: each round
/// opens a template, fills it and places the prompt in the composer.
#[component]
pub fn Prompt07() -> impl IntoView {
    let message = RwSignal::new(String::new());
    let round = RwSignal::new(0usize);
    let templates = PromptTemplatesHandle::default();
    let use_prompt = Callback::new(move |prompt: String| {
        let note = format!("Prompt placed in the composer: {prompt}");
        message.set(note);
    });
    let reset_demo = move || {
        templates.act(|actions| actions.reset.run(()));
        message.set(String::new());
        round.update(|current| *current += 1);
    };
    let steps = Signal::derive(move || steps_of_round(round.get(), templates));
    let options = AutoplayOptions::new()
        .loop_after(2400.0)
        .on_reset(reset_demo);
    let demo = use_autoplay::<Div>(steps, options);
    use_kept_height(demo.node_ref);
    let spoken = Signal::derive(move || {
        let text = message.get();
        spoken_unless(demo.is_autoplaying.get(), &text).to_string()
    });

    view! {
        <div node_ref=demo.node_ref class="flex w-full max-w-[44rem] flex-col gap-3">
            <PromptTemplates handle=templates on_use=use_prompt />
            <LiveRegion message=spoken />
        </div>
    }
}
