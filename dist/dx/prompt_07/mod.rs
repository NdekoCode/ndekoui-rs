use std::collections::HashMap;

use dioxus::prelude::*;
use ndekoui_dioxus::icons::{FileTextIcon, SearchIcon, XIcon};
use ndekoui_dioxus::motion::{
    CubicBezier, PresenceMode, PresenceMotion, PresenceRow, Target, Transition, TravelGroup,
    use_presence_list, use_row_presence, use_travel, use_travel_group,
};
use ndekoui_dioxus::{cn, use_id, use_prefers_reduced_motion};

use self::parts::marked::{Marked, includes_query};
use crate::components::motion_number::MotionNumber;
use crate::components::motion_word_roll::{WordRoll, WordRollWord};
use crate::components::use_autoplay::{AutoplayOptions, AutoplayStep, use_autoplay};
use crate::components::use_kept_height::use_kept_height;
use crate::components::use_timeouts::use_timeouts;
use crate::components::demonstration::{
    PRESS_LEAD_MS, hold, key_delay_of, prefixes_of, pressed_solid_of, spoken_unless, use_press,
};
use crate::components::motion_presets::spring_of;
use crate::components::recipes::ControlSize;
use crate::components::words::count_of;
use crate::components::animated_size::AnimatedSize;
use crate::components::button::{Button, ButtonSize, ButtonVariant};
use crate::components::copy_button::CopyButton;
use crate::components::input::Input;
use crate::components::live_region::LiveRegion;
use crate::components::morph_button::{MorphButton, MorphLabels, MorphState};
use crate::components::select::{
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

/// Focuses the template button the sent selector finds once the page
/// shows it.
const FOCUS_TEMPLATE: &str = r#"
const selector = await dioxus.recv();
requestAnimationFrame(() => {
  document.querySelector(selector)?.focus();
});
"#;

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

#[derive(Clone, Copy, PartialEq)]
struct EditorActions {
    press: Callback<()>,
    use_prompt: Callback<()>,
}

#[derive(Clone, Copy, PartialEq)]
struct TemplatesActions {
    activate: Callback<&'static str>,
    fill: Callback<(&'static str, String)>,
    reset: Callback<()>,
}

/// Runs what the list and the editor do, for a demonstration.
#[derive(Clone, Copy, PartialEq)]
struct PromptTemplatesHandle {
    actions: CopyValue<Option<TemplatesActions>>,
    editor: CopyValue<Option<EditorActions>>,
}

impl PromptTemplatesHandle {
    fn act(&self, run: impl FnOnce(TemplatesActions)) {
        let Some(actions) = self.actions.cloned() else {
            return;
        };
        run(actions);
    }

    fn press(&self) {
        let Some(editor) = self.editor.cloned() else {
            return;
        };
        editor.press.call(());
    }

    fn use_prompt(&self) {
        let Some(editor) = self.editor.cloned() else {
            return;
        };
        editor.use_prompt.call(());
    }
}

fn use_templates_handle() -> PromptTemplatesHandle {
    let actions = use_hook(|| CopyValue::new(None));
    let editor = use_hook(|| CopyValue::new(None));
    PromptTemplatesHandle { actions, editor }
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

fn step_of(key: &Key) -> isize {
    if *key == Key::ArrowDown {
        return 1;
    }
    if *key == Key::ArrowUp {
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

fn focus_template(list_mark: &str, id: &str) {
    let selector = format!("[data-ndekoui-templates=\"{list_mark}\"] [data-template=\"{id}\"]");
    let script = document::eval(FOCUS_TEMPLATE);
    let _ = script.send(selector);
}

/// A blank written in the sentence, as wide as its text.
#[component]
fn InlineText(field: TemplateField, value: String, on_change: EventHandler<String>) -> Element {
    let sizer = sizer_text_of(&value, field.label);
    let is_empty = value.trim().is_empty();
    let classes = cn(&[INLINE_FIELD, INLINE_FOCUS, field_tone_of(&field, is_empty)]);
    rsx! {
        span { class: "inline-grid max-w-full align-baseline",
            span {
                aria_hidden: "true",
                class: "invisible col-start-1 row-start-1 truncate px-1.5 text-[13px] whitespace-pre",
                "{sizer}"
            }
            input {
                value,
                oninput: move |event: FormEvent| on_change.call(event.value()),
                placeholder: field.label,
                aria_label: label_of(&field),
                class: classes,
            }
        }
    }
}

/// A choice picked in the sentence.
#[component]
fn InlineChoice(
    field: TemplateField,
    options: &'static [&'static str],
    value: String,
    on_change: EventHandler<String>,
) -> Element {
    let is_empty = value.is_empty();
    let classes = cn(&[INLINE_CHOICE, field_tone_of(&field, is_empty)]);
    let change = move |next: Option<String>| {
        let Some(next) = next else {
            return;
        };
        on_change.call(next);
    };
    rsx! {
        Select {
            items: items_of(options),
            value: select_value_of(&value),
            on_value_change: change,
            SelectTrigger {
                size: ControlSize::Sm,
                aria_label: field.label,
                class: classes,
                SelectValue { placeholder: field.label }
            }
            SelectContent {
                for option in options {
                    SelectItem { key: "{option}", value: option.to_string(), "{option}" }
                }
            }
        }
    }
}

/// One piece of the sentence: words, a blank or a choice.
fn sentence_part_of(
    index: usize,
    part: &TemplatePart,
    values: &TemplateValues,
    on_value_change: EventHandler<(&'static str, String)>,
) -> Element {
    let field = match part {
        TemplatePart::Text(words) => {
            return rsx! {
                span { key: "{index}", "{words}" }
            };
        }
        TemplatePart::Field(field) => *field,
    };
    let value = raw_value_of(values, field.id);
    let change = move |next: String| on_value_change.call((field.id, next));
    match field.kind {
        FieldKind::Choice(options) => rsx! {
            InlineChoice {
                key: "{index}",
                field,
                options,
                value,
                on_change: change,
            }
        },
        FieldKind::Optional { before, after } => rsx! {
            span { key: "{index}",
                span { class: "text-muted-foreground", "{before}" }
                InlineText { field, value, on_change: change }
                span { class: "text-muted-foreground", "{after}" }
            }
        },
        FieldKind::Text => rsx! {
            InlineText {
                key: "{index}",
                field,
                value,
                on_change: change,
            }
        },
    }
}

/// The template as a sentence, its blanks and choices written in place.
#[component]
fn TemplateSentence(
    template: PromptTemplate,
    values: TemplateValues,
    on_value_change: EventHandler<(&'static str, String)>,
) -> Element {
    let numbered = template.parts.iter().enumerate();
    let parts =
        numbered.map(|(index, part)| sentence_part_of(index, part, &values, on_value_change));
    rsx! {
        div { class: "text-[15px] leading-9 text-pretty", {parts} }
    }
}

/// One piece of the prompt as it will be sent.
fn preview_part_of(index: usize, part: &TemplatePart, values: &TemplateValues) -> Option<Element> {
    let field = match part {
        TemplatePart::Text(words) => {
            let shown = rsx! {
                span { key: "{index}", "{words}" }
            };
            return Some(shown);
        }
        TemplatePart::Field(field) => field,
    };
    let value = value_of(values, field);
    let is_empty = value.is_empty();
    if let FieldKind::Optional { before, after } = field.kind {
        if is_empty {
            return None;
        }
        let shown = rsx! {
            span { key: "{index}",
                "{before}"
                span { class: "text-primary-ink", "{value}" }
                "{after}"
            }
        };
        return Some(shown);
    }
    if is_empty {
        let label = field.label;
        let missing = rsx! {
            span {
                key: "{index}",
                class: "bg-warning/15 text-warning-foreground rounded-[3px] px-0.5",
                "[{label}]"
            }
        };
        return Some(missing);
    }
    let shown = rsx! {
        span { key: "{index}", class: "text-primary-ink", "{value}" }
    };
    Some(shown)
}

/// The prompt as it will be sent, the missing blanks marked.
#[component]
fn PreviewText(template: PromptTemplate, values: TemplateValues) -> Element {
    let numbered = template.parts.iter().enumerate();
    let parts = numbered.filter_map(|(index, part)| preview_part_of(index, part, &values));
    rsx! {
        p { class: "text-[13px] leading-6 text-pretty whitespace-pre-wrap", {parts} }
    }
}

/// A template's sentence, its preview and the button that places it in the
/// composer once every blank it needs is filled.
#[component]
fn TemplateEditor(
    template: PromptTemplate,
    values: TemplateValues,
    on_value_change: EventHandler<(&'static str, String)>,
    on_use: EventHandler<String>,
    handle: PromptTemplatesHandle,
) -> Element {
    let mut send_state = use_signal(|| MorphState::Idle);
    let timeouts = use_timeouts();
    let (pressed, press) = use_press::<&'static str>();
    let field_count = fields_of(&template).len();
    let filled_count = filled_count_of(&template, &values);
    let missing = missing_field_of(&template, &values);
    let is_ready = missing.is_none();
    let prompt = final_prompt_of(&template, &values);
    let tokens = token_estimate_of(&prompt);
    let filled_number = number_of(filled_count);
    let filled = WordRollWord::node(
        "filled",
        filled_count.to_string(),
        rsx! {
            MotionNumber { value: filled_number }
        },
    );
    let total = field_count.to_string();
    let filled_words = vec![filled, "of".into(), total.into(), "filled".into()];
    let labels = MorphLabels {
        idle: action_label_of(missing),
        busy: "Sending".to_string(),
        done: "In the composer".to_string(),
    };
    let sent = prompt.clone();
    let mut use_prompt = move || {
        if !is_ready {
            return;
        }
        send_state.set(MorphState::Busy);
        let sent = sent.clone();
        timeouts.schedule(
            move || {
                send_state.set(MorphState::Done);
                on_use.call(sent);
            },
            MORPH_HOLD_MS,
        );
        timeouts.schedule(
            move || send_state.set(MorphState::Idle),
            MORPH_HOLD_MS + DONE_HOLD_MS,
        );
    };
    let press_callback = use_callback(move |()| press.call("use"));
    let use_callback_handle = {
        let mut use_prompt = use_prompt.clone();
        use_callback(move |()| use_prompt())
    };
    let mut kept = handle.editor;
    kept.set(Some(EditorActions {
        press: press_callback,
        use_prompt: use_callback_handle,
    }));
    let is_pressed = pressed() == Some("use");
    let send_class = pressed_solid_of(is_pressed);
    let preview_values = values.clone();

    rsx! {
        div { class: "flex min-w-0 flex-col gap-4",
            div { class: "flex flex-col gap-1",
                div { class: "flex items-baseline justify-between gap-3",
                    h3 { class: "text-sm font-medium", "{template.title}" }
                    p { class: "text-muted-foreground shrink-0 text-xs",
                        WordRoll { words: filled_words, value: filled_number }
                    }
                }
                TemplateSentence { template, values, on_value_change }
            }
            div { class: "bg-foreground/[0.03] dark:bg-foreground/[0.05] flex flex-col gap-3 rounded-lg p-3",
                div { class: "flex items-center justify-between gap-2",
                    p { class: "text-muted-foreground text-xs", "Preview" }
                    p { class: "text-muted-foreground text-xs",
                        "about "
                        MotionNumber { value: number_of(tokens) }
                        " tokens"
                    }
                }
                AnimatedSize {
                    PreviewText { template, values: preview_values }
                }
                div { class: "flex flex-wrap items-center justify-end gap-2",
                    CopyButton {
                        text: prompt,
                        label: "Copy the prompt",
                        class: "size-8",
                    }
                    MorphButton {
                        r#type: "button",
                        size: ButtonSize::Sm,
                        state: send_state(),
                        labels,
                        disabled: !is_ready,
                        onclick: move |_| use_prompt(),
                        class: send_class,
                    }
                }
            }
        }
    }
}

/// The highlight under the open template, gliding from the one opened
/// before.
#[component]
fn Highlight(travel: TravelGroup, transition: Transition) -> Element {
    let mark = use_travel(travel, transition);
    rsx! {
        span {
            "data-ndekoui-travel": mark.mark(),
            onmounted: move |event| mark.on_mounted(event),
            aria_hidden: "true",
            class: HIGHLIGHT,
        }
    }
}

/// A template of the list: its title, its number of fields, and the
/// highlight while it is open.
#[component]
fn TemplateRow(
    template: PromptTemplate,
    is_active: bool,
    tab_index: i32,
    query: String,
    highlight: TravelGroup,
    spring: Transition,
    on_activate: EventHandler<&'static str>,
    on_keys: EventHandler<KeyboardEvent>,
) -> Element {
    let field_count = fields_of(&template).len();
    let fields_text = count_of(field_count, "field", None);
    let title = template.title.to_string();
    let classes = cn(&[LIST_BUTTON, list_tone_of(is_active)]);
    rsx! {
        li {
            button {
                r#type: "button",
                "data-template": template.id,
                aria_current: current_of(is_active),
                tabindex: tab_index,
                onclick: move |_| on_activate.call(template.id),
                onkeydown: move |event| on_keys.call(event),
                class: classes,
                if is_active {
                    Highlight { travel: highlight, transition: spring }
                }
                FileTextIcon { class: "relative size-4 shrink-0" }
                span { class: "relative min-w-0 flex-1",
                    span { class: "block truncate text-[13px] font-medium",
                        Marked { text: title, query }
                    }
                    span { class: "text-muted-foreground block text-xs", "{fields_text}" }
                }
            }
        }
    }
}

/// The templates that match the search, the open one highlighted.
#[component]
fn TemplateList(active_id: Signal<&'static str>, query: Signal<String>) -> Element {
    let mut active_id = active_id;
    let mut query = query;
    let mut is_list_mounted = use_signal(|| false);
    let list_mark = use_id();
    let highlight = use_travel_group();
    let search_id = use_id();
    let should_reduce_motion = use_prefers_reduced_motion();
    let spring = spring_of(should_reduce_motion());
    let typed = query.cloned();
    let matching = matching_of(&typed);
    let is_empty = matching.is_empty();
    let trimmed = typed.trim().to_string();
    let active = active_id();
    let tab_stop_id = tab_stop_of(active, &matching);
    let shown_list_mark = is_list_mounted().then(|| list_mark.clone());
    let move_from_keys = move |event: KeyboardEvent| {
        let step = step_of(&event.key());
        if step == 0 {
            return;
        }
        event.prevent_default();
        let shown = matching_of(&query.read());
        let current = active_id();
        let index = shown
            .iter()
            .position(|template| template.id == current)
            .unwrap_or_default();
        let next_index = moved_index_of(index, step, shown.len());
        let Some(next) = shown.get(next_index) else {
            return;
        };
        active_id.set(next.id);
        focus_template(&list_mark, next.id);
    };
    rsx! {
        div { class: "flex min-w-0 flex-col gap-2",
            div { class: "relative",
                label { r#for: search_id.clone(), class: "sr-only", "Search templates" }
                SearchIcon { class: "text-muted-foreground pointer-events-none absolute start-2.5 top-1/2 size-4 -translate-y-1/2" }
                Input {
                    id: search_id.clone(),
                    r#type: "search",
                    value: typed.clone(),
                    on_value_change: move |next: String| query.set(next),
                    placeholder: "Search templates",
                    class: "ps-8",
                }
            }
            ul {
                aria_label: "Templates",
                class: "flex flex-col",
                "data-ndekoui-templates": shown_list_mark,
                onmounted: move |_| is_list_mounted.set(true),
                for template in matching {
                    TemplateRow {
                        key: "{template.id}",
                        template,
                        is_active: template.id == active,
                        tab_index: tab_index_of(template.id, tab_stop_id),
                        query: typed.clone(),
                        highlight,
                        spring,
                        on_activate: move |id: &'static str| active_id.set(id),
                        on_keys: move_from_keys.clone(),
                    }
                }
            }
            if is_empty {
                div { class: "bg-foreground/[0.03] dark:bg-foreground/[0.05] flex flex-col items-center gap-2 rounded-lg px-3 py-5 text-center",
                    p { class: "text-muted-foreground text-[13px]",
                        "No template matches “{trimmed}”"
                    }
                    Button {
                        r#type: "button",
                        variant: ButtonVariant::Outline,
                        size: ButtonSize::Sm,
                        onclick: move |_| query.set(String::new()),
                        XIcon {}
                        "Clear the search"
                    }
                }
            }
        }
    }
}

/// The open template's editor, fading in when another one opens.
#[component]
fn EditorSlot(
    template_id: &'static str,
    presence: PresenceRow,
    values: TemplateValues,
    on_value_change: EventHandler<(&'static str, String)>,
    on_use: EventHandler<String>,
    handle: PromptTemplatesHandle,
) -> Element {
    let presence = use_row_presence(presence, editor_motion());
    let template = template_of(template_id);
    rsx! {
        div {
            class: "min-w-0",
            style: presence.style(),
            "data-ndekoui-presence": presence.mark(),
            onmounted: move |mounted| presence.on_mounted(mounted),
            if let Some(template) = template {
                TemplateEditor {
                    template,
                    values,
                    on_value_change,
                    on_use,
                    handle,
                }
            }
        }
    }
}

/// A list of prompt templates beside the editor of the open one.
#[component]
fn PromptTemplates(handle: PromptTemplatesHandle, on_use: EventHandler<String>) -> Element {
    let first_id = TEMPLATES[0].id;
    let mut active_id = use_signal(|| first_id);
    let mut query = use_signal(String::new);
    let mut values = use_signal(seed_values);
    let mut change_value = move |(field_id, value): (&'static str, String)| {
        let template_id = active_id();
        values.with_mut(|all| {
            let for_template = all.entry(template_id).or_default();
            for_template.insert(field_id, value);
        });
    };
    let activate_callback = use_callback(move |id: &'static str| active_id.set(id));
    let fill_callback = use_callback(move |change: (&'static str, String)| change_value(change));
    let reset_callback = use_callback(move |()| {
        active_id.set(first_id);
        query.set(String::new());
        values.set(seed_values());
    });
    let mut kept = handle.actions;
    kept.set(Some(TemplatesActions {
        activate: activate_callback,
        fill: fill_callback,
        reset: reset_callback,
    }));
    let shown = vec![active_id()];
    let editors = use_presence_list(&shown, |id: &&'static str| *id, PresenceMode::Sync);
    let editor_rows = editors.rows();
    let all_values = values.cloned();
    rsx! {
        div { class: "@container bg-card hairline-ring ring-border rounded-xl p-4 shadow-[0_1px_2px_rgb(0_0_0/0.04)]",
            div { class: "grid gap-4 @xl:grid-cols-[13rem_minmax(0,1fr)] @xl:gap-5",
                TemplateList { active_id, query }
                for row in editor_rows {
                    EditorSlot {
                        key: "{row.key}",
                        template_id: row.item,
                        presence: row.presence,
                        values: values_for(&all_values, row.item),
                        on_value_change: move |change: (&'static str, String)| change_value(change),
                        on_use,
                        handle,
                    }
                }
            }
        }
    }
}

fn steps_of_blank(blank: &DemoBlank, templates: PromptTemplatesHandle) -> Vec<AutoplayStep> {
    let field_id = blank.field_id;
    if !blank.is_typed {
        let value = blank.value.to_string();
        let pick = move || templates.act(|actions| actions.fill.call((field_id, value.clone())));
        return vec![AutoplayStep::new(800.0, pick)];
    }
    let prefixes = prefixes_of(blank.value);
    let typed = prefixes.into_iter().enumerate();
    let steps = typed.map(|(index, prefix)| {
        let after = key_delay_of(index, 800, 55) as f64;
        AutoplayStep::new(after, move || {
            templates.act(|actions| actions.fill.call((field_id, prefix.clone())))
        })
    });
    steps.collect()
}

fn steps_of_round(round: usize, templates: PromptTemplatesHandle) -> Vec<AutoplayStep> {
    let fill = &DEMO_FILLS[round % DEMO_FILLS.len()];
    let template_id = fill.template_id;
    let mut steps = vec![AutoplayStep::new(1600.0, move || {
        templates.act(|actions| actions.activate.call(template_id));
    })];
    for blank in &fill.blanks {
        steps.extend(steps_of_blank(blank, templates));
    }
    let finish = (MORPH_HOLD_MS + DONE_HOLD_MS + 300) as f64;
    steps.extend([
        AutoplayStep::new(900.0, move || templates.press()),
        AutoplayStep::new(PRESS_LEAD, move || templates.use_prompt()),
        AutoplayStep::new(finish, hold),
    ]);
    steps
}

/// Prompt templates with blanks written in the sentence itself: each round
/// opens a template, fills it and places the prompt in the composer.
#[component]
pub fn Prompt07() -> Element {
    let mut message = use_signal(String::new);
    let mut round = use_signal(|| 0usize);
    let templates = use_templates_handle();
    let steps = steps_of_round(round(), templates);
    let options = AutoplayOptions::new().loop_after(2400.0).on_reset(move || {
        templates.act(|actions| actions.reset.call(()));
        message.set(String::new());
        round.with_mut(|current| *current += 1);
    });
    let autoplay = use_autoplay(steps, options);
    let kept = use_kept_height();
    let place_prompt = move |prompt: String| {
        let note = format!("Prompt placed in the composer: {prompt}");
        message.set(note);
    };
    let text = message.cloned();
    let spoken = spoken_unless(autoplay.is_autoplaying(), &text).to_string();

    rsx! {
        div {
            class: "flex w-full max-w-[44rem] flex-col gap-3",
            "data-ndekoui-autoplay": autoplay.mark(),
            "data-ndekoui-kept-height": kept.mark(),
            onmounted: move |event: MountedEvent| {
                autoplay.on_mounted(event.clone());
                kept.on_mounted(event);
            },
            PromptTemplates { handle: templates, on_use: place_prompt }
            LiveRegion { message: spoken }
        }
    }
}

/// The parts this component shares with others of its category.
pub mod parts;
