use std::collections::HashMap;

use gpui::{KeyDownEvent, Role};
use ndekoui_gpui::control::prevent_default;
use ndekoui_gpui::drawing::Roots;
use ndekoui_gpui::html::WebKey;
use ndekoui_gpui::icons::{FileTextIcon, SearchIcon, XIcon};
use ndekoui_gpui::motion::{
    CubicBezier, PresenceMode, PresenceMotion, PresenceRow, Target, Transition, TravelGroup,
    use_presence_list, use_row_presence, use_travel, use_travel_group,
};
use ndekoui_gpui::prelude::*;
use ndekoui_gpui::text_field::FormEvent;
use ndekoui_gpui::{html, page};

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

use super::parts::marked::{Marked, includes_query};

const MORPH_HOLD_MS: u64 = 650;

const DONE_HOLD_MS: u64 = 1500;

const PRESS_LEAD: f64 = PRESS_LEAD_MS as f64;

/// What a browser gives to a text field that has no width of its own.
const INPUT_WIDTH: Pixels = px(158.0);

fn inline_focus_look() -> Look {
    Look::new().focus_visible(|look| look.ring(px(3.0), theme().ring.opacity(0.25)))
}

fn inline_field_look() -> Look {
    Look::new()
        .col_start(1)
        .row_start(1)
        .h_6()
        .w_full()
        .min_w_0()
        .rounded(theme().radius_md)
        .px_1p5()
        .text_size(px(13.0))
        .line_height(px(20.0))
        .transition(Moves::COLORS | Moves::SHADOW, 150, Curve::Default)
        .placeholder(|look| look.text_color(theme().muted_foreground.opacity(0.8)))
}

fn inline_choice_look() -> Look {
    Look::new()
        .flex()
        .h_6()
        .w_auto()
        .gap_1()
        .px_1p5()
        .text_size(px(13.0))
        .shadow_none()
        .md(|look| look.text_size(px(13.0)))
}

fn list_button_look() -> Look {
    Look::new()
        .relative()
        .flex()
        .w_full()
        .cursor_pointer()
        .items_center()
        .gap_2p5()
        .rounded(theme().radius_md)
        .px_2()
        .py_2()
        .text_left()
        .focus_visible(|look| look.ring(px(3.0), theme().ring.opacity(0.25)))
}

fn highlight_look() -> Look {
    Look::new()
        .bg(theme().foreground.opacity(0.05))
        .absolute()
        .inset_0()
        .rounded(theme().radius_md)
        .dark(|look| look.bg(theme().foreground.opacity(0.07)))
}

const EDITOR_ARRIVAL: Transition = Transition::tween(0.2, CubicBezier::new(0.42, 0.0, 0.58, 1.0));

#[derive(Clone, Copy, PartialEq)]
enum FieldKind {
    Text,
    Choice(&'static [&'static str]),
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

#[derive(Clone)]
struct DemoBlank {
    field_id: &'static str,
    value: &'static str,
    is_typed: bool,
}

struct DemoFill {
    template_id: &'static str,
    blanks: [DemoBlank; 3],
}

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

#[derive(Clone, PartialEq)]
struct EditorActions {
    press: Callback<()>,
    use_prompt: Callback<()>,
}

#[derive(Clone, PartialEq)]
struct TemplatesActions {
    activate: Callback<&'static str>,
    fill: Callback<(&'static str, String)>,
    reset: Callback<()>,
}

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

#[track_caller]
fn use_templates_handle(window: &mut Window, cx: &mut App) -> PromptTemplatesHandle {
    let actions = use_hook(window, cx, || CopyValue::new(None));
    let editor = use_hook(window, cx, || CopyValue::new(None));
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

fn field_tone_of(field: &TemplateField, is_empty: bool) -> Look {
    let is_optional = matches!(field.kind, FieldKind::Optional { .. });
    let is_open_slot = is_optional && is_empty;
    if is_open_slot {
        return Look::new()
            .hairline_border()
            .border_dashed()
            .border_color(theme().foreground.opacity(0.3))
            .bg(transparent_black());
    }
    if is_empty {
        return Look::new()
            .bg(theme().card)
            .ring(theme().hairline, theme().foreground.opacity(0.15))
            .dark(|look| look.bg(theme().foreground.opacity(0.04)));
    }
    Look::new()
        .bg(theme().primary.opacity(0.08))
        .ring(theme().hairline, theme().primary.opacity(0.25))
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

fn list_tone_of(is_active: bool) -> Look {
    if is_active {
        return Look::new().text_color(theme().foreground);
    }
    Look::new()
        .text_color(theme().muted_foreground)
        .hover(|look| look.text_color(theme().foreground))
}

fn step_of(key: &WebKey) -> isize {
    if *key == WebKey::ArrowDown {
        return 1;
    }
    if *key == WebKey::ArrowUp {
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
    page::focus_on(&selector);
}

struct InlineText {
    key: Key,
    field: TemplateField,
    value: String,
    on_change: EventHandler<String>,
}

component!(InlineText);

impl InlineText {
    #[track_caller]
    pub fn new(field: TemplateField) -> Self {
        Self {
            key: Key::here(),
            field,
            value: String::new(),
            on_change: Callback::new(|_| {}),
        }
    }

    pub fn value(mut self, value: impl Into<String>) -> Self {
        self.value = value.into();
        self
    }

    pub fn on_change(mut self, on_change: impl Fn(String) + 'static) -> Self {
        self.on_change = Callback::new(on_change);
        self
    }
}

impl RenderOnce for InlineText {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self {
            field,
            value,
            on_change,
            ..
        } = self;

        let sizer = sizer_text_of(&value, field.label);
        let is_empty = value.trim().is_empty();
        let looks = cn([
            inline_field_look(),
            inline_focus_look(),
            field_tone_of(&field, is_empty),
        ]);
        div()
            .look(Look::new().grid().min_w(INPUT_WIDTH).max_w_full())
            .child(
                div()
                    .look(
                        Look::new()
                            .invisible()
                            .col_start(1)
                            .row_start(1)
                            .truncate()
                            .px_1p5()
                            .text_size(px(13.0))
                            .whitespace_nowrap(),
                    )
                    .data("aria-hidden", true)
                    .child(sizer),
            )
            .child(
                html::input()
                    .look(looks)
                    .value(value)
                    .on_input(move |event: FormEvent| on_change.call(event.value()))
                    .placeholder(field.label)
                    .aria_label(label_of(&field)),
            )
    }
}

struct InlineChoice {
    key: Key,
    field: TemplateField,
    options: &'static [&'static str],
    value: String,
    on_change: EventHandler<String>,
}

component!(InlineChoice);

impl InlineChoice {
    #[track_caller]
    pub fn new(field: TemplateField, options: &'static [&'static str]) -> Self {
        Self {
            key: Key::here(),
            field,
            options,
            value: String::new(),
            on_change: Callback::new(|_| {}),
        }
    }

    pub fn value(mut self, value: impl Into<String>) -> Self {
        self.value = value.into();
        self
    }

    pub fn on_change(mut self, on_change: impl Fn(String) + 'static) -> Self {
        self.on_change = Callback::new(on_change);
        self
    }
}

impl RenderOnce for InlineChoice {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self {
            field,
            options,
            value,
            on_change,
            ..
        } = self;

        let is_empty = value.is_empty();
        let looks = cn([inline_choice_look(), field_tone_of(&field, is_empty)]);
        let change = move |next: Option<String>| {
            let Some(next) = next else {
                return;
            };
            on_change.call(next);
        };
        Select::new()
            .items(items_of(options))
            .value(select_value_of(&value))
            .on_value_change(change)
            .child(
                SelectTrigger::new()
                    .look(looks)
                    .size(ControlSize::Sm)
                    .aria_label(field.label)
                    .child(SelectValue::new().placeholder(field.label)),
            )
            .child(SelectContent::new().children(options.iter().map(|option| {
                SelectItem::new()
                    .key(*option)
                    .value(option.to_string())
                    .child(*option)
            })))
    }
}

fn sentence_part_of(
    index: usize,
    part: &TemplatePart,
    values: &TemplateValues,
    on_value_change: EventHandler<(&'static str, String)>,
) -> Roots {
    let field = match part {
        TemplatePart::Text(words) => {
            return Roots::new().child(*words);
        }
        TemplatePart::Field(field) => *field,
    };
    let value = raw_value_of(values, field.id);
    let change = {
        let field = field.clone();
        move |next: String| on_value_change.call((field.id, next))
    };
    match field.kind {
        FieldKind::Choice(options) => {
            let choice = InlineChoice::new(field, options)
                .key(index)
                .value(value)
                .on_change(change);
            Roots::new().child(choice)
        }
        FieldKind::Optional { before, after } => {
            let aside = Look::new().text_color(theme().muted_foreground);
            let text = InlineText::new(field)
                .key(index)
                .value(value)
                .on_change(change);
            Roots::new()
                .children(html::words(before, aside.clone()))
                .child(text)
                .children(html::words(after, aside))
        }
        FieldKind::Text => {
            let text = InlineText::new(field)
                .key(index)
                .value(value)
                .on_change(change);
            Roots::new().child(text)
        }
    }
}

struct TemplateSentence {
    key: Key,
    template: PromptTemplate,
    values: TemplateValues,
    on_value_change: EventHandler<(&'static str, String)>,
}

component!(TemplateSentence);

impl TemplateSentence {
    #[track_caller]
    pub fn new(template: PromptTemplate) -> Self {
        Self {
            key: Key::here(),
            template,
            values: Default::default(),
            on_value_change: Callback::new(|_| {}),
        }
    }

    pub fn values(mut self, values: TemplateValues) -> Self {
        self.values = values;
        self
    }

    pub fn on_value_change(
        mut self,
        on_value_change: impl Fn((&'static str, String)) + 'static,
    ) -> Self {
        self.on_value_change = Callback::new(on_value_change);
        self
    }
}

impl RenderOnce for TemplateSentence {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self {
            template,
            values,
            on_value_change,
            ..
        } = self;

        let numbered = template.parts.iter().enumerate();
        let parts = numbered.flat_map(|(index, part)| {
            sentence_part_of(index, part, &values, on_value_change.clone())
        });
        div()
            .look(Look::new().text_size(px(15.0)).line_height(rems(2.25)))
            .children(parts)
    }
}

fn preview_part_of(part: &TemplatePart, values: &TemplateValues) -> Roots {
    let field = match part {
        TemplatePart::Text(words) => return Roots::new().child(*words),
        TemplatePart::Field(field) => field,
    };
    let value = value_of(values, field);
    let is_empty = value.is_empty();
    let filled = div()
        .look(Look::new().text_color(theme().primary_ink))
        .child(value);
    if let FieldKind::Optional { before, after } = field.kind {
        if is_empty {
            return Roots::new();
        }
        return Roots::new().child(before).child(filled).child(after);
    }
    if is_empty {
        let label = field.label;
        let missing = div()
            .look(
                Look::new()
                    .bg(theme().warning.opacity(0.15))
                    .text_color(theme().warning_foreground)
                    .rounded(px(3.0))
                    .px_0p5(),
            )
            .child(format!("[{label}]"));
        return Roots::new().child(missing);
    }
    Roots::new().child(filled)
}

struct PreviewText {
    key: Key,
    template: PromptTemplate,
    values: TemplateValues,
}

component!(PreviewText);

impl PreviewText {
    #[track_caller]
    pub fn new(template: PromptTemplate) -> Self {
        Self {
            key: Key::here(),
            template,
            values: Default::default(),
        }
    }

    pub fn values(mut self, values: TemplateValues) -> Self {
        self.values = values;
        self
    }
}

impl RenderOnce for PreviewText {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self {
            template, values, ..
        } = self;

        let parts = template.parts.iter();
        let parts = parts.flat_map(|part| preview_part_of(part, &values));
        div()
            .look(
                Look::new()
                    .text_size(px(13.0))
                    .line_height(rems(1.5))
                    .whitespace_normal(),
            )
            .children(parts)
    }
}

struct TemplateEditor {
    key: Key,
    template: PromptTemplate,
    values: TemplateValues,
    on_value_change: EventHandler<(&'static str, String)>,
    on_use: EventHandler<String>,
    handle: PromptTemplatesHandle,
}

component!(TemplateEditor);

impl TemplateEditor {
    #[track_caller]
    pub fn new(template: PromptTemplate, handle: PromptTemplatesHandle) -> Self {
        Self {
            key: Key::here(),
            template,
            values: Default::default(),
            on_value_change: Callback::new(|_| {}),
            on_use: Callback::new(|_| {}),
            handle,
        }
    }

    pub fn values(mut self, values: TemplateValues) -> Self {
        self.values = values;
        self
    }

    pub fn on_value_change(
        mut self,
        on_value_change: impl Fn((&'static str, String)) + 'static,
    ) -> Self {
        self.on_value_change = Callback::new(on_value_change);
        self
    }

    pub fn on_use(mut self, on_use: impl Fn(String) + 'static) -> Self {
        self.on_use = Callback::new(on_use);
        self
    }
}

impl RenderOnce for TemplateEditor {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            template,
            values,
            on_value_change,
            on_use,
            handle,
            ..
        } = self;

        let send_state = use_signal(window, cx, || MorphState::Idle);
        let timeouts = use_timeouts(window, cx);
        let (pressed, press) = use_press::<&'static str>(window, cx);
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
            MotionNumber::new().value(filled_number).into_any_element(),
        );
        let total = field_count.to_string();
        let filled_words = vec![filled, "of".into(), total.into(), "filled".into()];
        let labels = MorphLabels {
            idle: action_label_of(missing),
            busy: "Sending".to_string(),
            done: "In the composer".to_string(),
        };
        let sent = prompt.clone();
        let use_prompt = {
            let is_ready = is_ready.clone();
            let send_state = send_state.clone();
            move || {
                if !is_ready {
                    return;
                }
                send_state.set(MorphState::Busy);
                let sent = sent.clone();
                timeouts.schedule(
                    {
                        let on_use = on_use.clone();
                        let send_state = send_state.clone();
                        move || {
                            send_state.set(MorphState::Done);
                            on_use.call(sent);
                        }
                    },
                    MORPH_HOLD_MS,
                );
                timeouts.schedule(
                    {
                        let send_state = send_state.clone();
                        move || send_state.set(MorphState::Idle)
                    },
                    MORPH_HOLD_MS + DONE_HOLD_MS,
                );
            }
        };
        let press_callback = use_callback(window, cx, move |()| press.call("use"));
        let use_callback_handle = {
            let use_prompt = use_prompt.clone();
            use_callback(window, cx, move |()| use_prompt())
        };
        let kept = handle.editor;
        kept.set(Some(EditorActions {
            press: press_callback,
            use_prompt: use_callback_handle,
        }));
        let is_pressed = pressed() == Some("use");
        let send_look = pressed_solid_of(is_pressed);
        let preview_values = values.clone();

        div()
            .look(Look::new().flex().min_w_0().flex_col().gap_4())
            .child(
                div()
                    .look(Look::new().flex().flex_col().gap_1())
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .flex()
                                    .items_baseline()
                                    .justify_between()
                                    .gap_3(),
                            )
                            .child(
                                div()
                                    .look(
                                        Look::new()
                                            .text_sm()
                                            .line_height(rems(1.25))
                                            .font_weight(FontWeight::MEDIUM),
                                    )
                                    .child(template.title),
                            )
                            .child(
                                div()
                                    .look(
                                        Look::new()
                                            .text_color(theme().muted_foreground)
                                            .flex_shrink_0()
                                            .text_xs()
                                            .line_height(rems(1.0)),
                                    )
                                    .child(
                                        WordRoll::new().words(filled_words).value(filled_number),
                                    ),
                            ),
                    )
                    .child(
                        TemplateSentence::new(template)
                            .values(values)
                            .on_value_change(move |event| on_value_change.call(event)),
                    ),
            )
            .child(
                div()
                    .look(
                        Look::new()
                            .bg(theme().foreground.opacity(0.03))
                            .flex()
                            .flex_col()
                            .gap_3()
                            .rounded(theme().radius_lg)
                            .p_3()
                            .dark(|look| look.bg(theme().foreground.opacity(0.05))),
                    )
                    .child(
                        div()
                            .look(Look::new().flex().items_center().justify_between().gap_2())
                            .child(
                                div()
                                    .look(
                                        Look::new()
                                            .text_color(theme().muted_foreground)
                                            .text_xs()
                                            .line_height(rems(1.0)),
                                    )
                                    .child("Preview"),
                            )
                            .child(
                                html::inline()
                                    .look(
                                        Look::new()
                                            .text_color(theme().muted_foreground)
                                            .text_xs()
                                            .line_height(rems(1.0)),
                                    )
                                    .child("about ")
                                    .child(MotionNumber::new().value(number_of(tokens)))
                                    .child(" tokens"),
                            ),
                    )
                    .child(
                        AnimatedSize::new()
                            .child(PreviewText::new(template).values(preview_values)),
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
                                CopyButton::new()
                                    .look(Look::new().size_8())
                                    .text(prompt)
                                    .label("Copy the prompt"),
                            )
                            .child(
                                MorphButton::new()
                                    .look(send_look)
                                    .r#type("button")
                                    .size(ButtonSize::Sm)
                                    .state(send_state())
                                    .labels(labels)
                                    .disabled(!is_ready)
                                    .on_click(move |_| use_prompt()),
                            ),
                    ),
            )
    }
}

struct Highlight {
    key: Key,
    travel: TravelGroup,
    transition: Transition,
}

component!(Highlight);

impl Highlight {
    #[track_caller]
    pub fn new(travel: TravelGroup, transition: Transition) -> Self {
        Self {
            key: Key::here(),
            travel,
            transition,
        }
    }
}

impl RenderOnce for Highlight {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            travel, transition, ..
        } = self;

        let mark = use_travel(window, cx, travel, transition);
        div()
            .look(highlight_look())
            .data("aria-hidden", true)
            .carried(mark)
    }
}

struct TemplateRow {
    key: Key,
    template: PromptTemplate,
    is_active: bool,
    tab_index: i32,
    query: String,
    highlight: TravelGroup,
    spring: Transition,
    on_activate: EventHandler<&'static str>,
    on_keys: EventHandler<KeyDownEvent>,
}

component!(TemplateRow);

impl TemplateRow {
    #[track_caller]
    pub fn new(template: PromptTemplate, highlight: TravelGroup, spring: Transition) -> Self {
        Self {
            key: Key::here(),
            template,
            is_active: false,
            tab_index: 0,
            query: String::new(),
            highlight,
            spring,
            on_activate: Callback::new(|_| {}),
            on_keys: Callback::new(|_| {}),
        }
    }

    pub fn is_active(mut self, is_active: bool) -> Self {
        self.is_active = is_active;
        self
    }

    pub fn tab_index(mut self, tab_index: i32) -> Self {
        self.tab_index = tab_index;
        self
    }

    pub fn query(mut self, query: impl Into<String>) -> Self {
        self.query = query.into();
        self
    }

    pub fn on_activate(mut self, on_activate: impl Fn(&'static str) + 'static) -> Self {
        self.on_activate = Callback::new(on_activate);
        self
    }

    pub fn on_keys(mut self, on_keys: impl Fn(KeyDownEvent) + 'static) -> Self {
        self.on_keys = Callback::new(on_keys);
        self
    }
}

impl RenderOnce for TemplateRow {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self {
            template,
            is_active,
            tab_index,
            query,
            highlight,
            spring,
            on_activate,
            on_keys,
            ..
        } = self;

        let field_count = fields_of(&template).len();
        let fields_text = count_of(field_count, "field", None);
        let title = template.title.to_string();
        let looks = cn([list_button_look(), list_tone_of(is_active)]);
        div().child(
            html::button()
                .look(looks)
                .data(format!("template={}", template.id), true)
                .when_some(current_of(is_active), |parent, text| {
                    parent.aria_current(text)
                })
                .tabindex(tab_index)
                .on_click(move |_| on_activate.call(template.id))
                .on_key_down(move |event| on_keys.call(event))
                .when(is_active, |parent| {
                    parent.child(Highlight::new(highlight, spring))
                })
                .child(FileTextIcon::new().look(Look::new().relative().size_4().flex_shrink_0()))
                .child(
                    div()
                        .look(Look::new().relative().min_w_0().flex_1())
                        .child(
                            div()
                                .look(
                                    Look::new()
                                        .block()
                                        .truncate()
                                        .text_size(px(13.0))
                                        .font_weight(FontWeight::MEDIUM),
                                )
                                .child(Marked::new().text(title).query(query)),
                        )
                        .child(
                            div()
                                .look(
                                    Look::new()
                                        .text_color(theme().muted_foreground)
                                        .block()
                                        .text_xs()
                                        .line_height(rems(1.0)),
                                )
                                .child(fields_text),
                        ),
                ),
        )
    }
}

struct TemplateList {
    key: Key,
    active_id: Signal<&'static str>,
    query: Signal<String>,
}

component!(TemplateList);

impl TemplateList {
    #[track_caller]
    pub fn new(active_id: Signal<&'static str>, query: Signal<String>) -> Self {
        Self {
            key: Key::here(),
            active_id,
            query,
        }
    }
}

impl RenderOnce for TemplateList {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            active_id, query, ..
        } = self;

        let active_id = active_id;
        let query = query;
        let is_list_mounted = use_signal(window, cx, || false);
        let list_mark = use_id(window, cx);
        let highlight = use_travel_group(window, cx);
        let search_id = use_id(window, cx);
        let should_reduce_motion = use_prefers_reduced_motion(window, cx);
        let spring = spring_of(should_reduce_motion());
        let typed = query.cloned();
        let matching = matching_of(&typed);
        let is_empty = matching.is_empty();
        let trimmed = typed.trim().to_string();
        let active = active_id();
        let tab_stop_id = tab_stop_of(active, &matching);
        let shown_list_mark = is_list_mounted().then(|| list_mark.clone());
        let move_from_keys = {
            let active_id = active_id.clone();
            let query = query.clone();
            move |event: KeyDownEvent| {
                let step = step_of(&html::key_of(&event));
                if step == 0 {
                    return;
                }
                prevent_default();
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
            }
        };
        div()
            .look(Look::new().flex().min_w_0().flex_col().gap_2())
            .child(
                div()
                    .look(Look::new().relative())
                    .child(
                        html::label()
                            .look(Look::new().sr_only())
                            .r#for(search_id.clone())
                            .child("Search templates"),
                    )
                    .child(
                        SearchIcon::new().look(
                            Look::new()
                                .text_color(theme().muted_foreground)
                                .pointer_events_none()
                                .absolute()
                                .left_2p5()
                                .top_1_2()
                                .size_4()
                                .translate_y(relative(-0.5)),
                        ),
                    )
                    .child(
                        Input::new()
                            .look(Look::new().pl_8())
                            .id(search_id.clone())
                            .r#type("search")
                            .value(typed.clone())
                            .on_value_change({
                                let query = query.clone();
                                move |next: String| query.set(next)
                            })
                            .placeholder("Search templates"),
                    ),
            )
            .child(
                html::tag()
                    .look(Look::new().flex().flex_col())
                    .role(Role::List)
                    .aria_label("Templates")
                    .when_some(shown_list_mark, |parent, mark| {
                        parent.data(format!("ndekoui-templates={}", mark), true)
                    })
                    .on_mounted(move |_| is_list_mounted.set(true))
                    .children(matching.into_iter().map(|template| {
                        TemplateRow::new(template, highlight, spring)
                            .key(template.id)
                            .is_active(template.id == active)
                            .tab_index(tab_index_of(template.id, tab_stop_id))
                            .query(typed.clone())
                            .on_activate({
                                let active_id = active_id.clone();
                                move |id: &'static str| active_id.set(id)
                            })
                            .on_keys(move_from_keys.clone())
                    })),
            )
            .when(is_empty, |parent| {
                parent.child(
                    div()
                        .look(
                            Look::new()
                                .bg(theme().foreground.opacity(0.03))
                                .flex()
                                .flex_col()
                                .items_center()
                                .gap_2()
                                .rounded(theme().radius_lg)
                                .px_3()
                                .py_5()
                                .text_center()
                                .dark(|look| look.bg(theme().foreground.opacity(0.05))),
                        )
                        .child(
                            div()
                                .look(
                                    Look::new()
                                        .text_color(theme().muted_foreground)
                                        .text_size(px(13.0)),
                                )
                                .child(format!("No template matches “{trimmed}”")),
                        )
                        .child(
                            Button::new()
                                .r#type("button")
                                .variant(ButtonVariant::Outline)
                                .size(ButtonSize::Sm)
                                .on_click(move |_| query.set(String::new()))
                                .child(XIcon::new())
                                .child("Clear the search"),
                        ),
                )
            })
    }
}

struct EditorSlot {
    key: Key,
    template_id: &'static str,
    presence: PresenceRow,
    values: TemplateValues,
    on_value_change: EventHandler<(&'static str, String)>,
    on_use: EventHandler<String>,
    handle: PromptTemplatesHandle,
}

component!(EditorSlot);

impl EditorSlot {
    #[track_caller]
    pub fn new(presence: PresenceRow, handle: PromptTemplatesHandle) -> Self {
        Self {
            key: Key::here(),
            template_id: "",
            presence,
            values: Default::default(),
            on_value_change: Callback::new(|_| {}),
            on_use: Callback::new(|_| {}),
            handle,
        }
    }

    pub fn template_id(mut self, template_id: &'static str) -> Self {
        self.template_id = template_id;
        self
    }

    pub fn values(mut self, values: TemplateValues) -> Self {
        self.values = values;
        self
    }

    pub fn on_value_change(
        mut self,
        on_value_change: impl Fn((&'static str, String)) + 'static,
    ) -> Self {
        self.on_value_change = Callback::new(on_value_change);
        self
    }

    pub fn on_use(mut self, on_use: impl Fn(String) + 'static) -> Self {
        self.on_use = Callback::new(on_use);
        self
    }
}

impl RenderOnce for EditorSlot {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            template_id,
            presence,
            values,
            on_value_change,
            on_use,
            handle,
            ..
        } = self;

        let presence = use_row_presence(window, cx, presence, editor_motion());
        let template = template_of(template_id);
        div()
            .look(cn([Look::new().min_w_0(), presence.look()]))
            .when_some(template, |parent, template| {
                parent.child(
                    TemplateEditor::new(template, handle)
                        .values(values)
                        .on_value_change(move |event| on_value_change.call(event))
                        .on_use(move |event| on_use.call(event)),
                )
            })
            .carried(presence)
    }
}

struct PromptTemplates {
    key: Key,
    handle: PromptTemplatesHandle,
    on_use: EventHandler<String>,
}

component!(PromptTemplates);

impl PromptTemplates {
    #[track_caller]
    pub fn new(handle: PromptTemplatesHandle) -> Self {
        Self {
            key: Key::here(),
            handle,
            on_use: Callback::new(|_| {}),
        }
    }

    pub fn on_use(mut self, on_use: impl Fn(String) + 'static) -> Self {
        self.on_use = Callback::new(on_use);
        self
    }
}

impl RenderOnce for PromptTemplates {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self { handle, on_use, .. } = self;

        let first_id = TEMPLATES[0].id;
        let active_id = use_signal(window, cx, || first_id);
        let query = use_signal(window, cx, String::new);
        let values = use_signal(window, cx, seed_values);
        let change_value = {
            let active_id = active_id.clone();
            let values = values.clone();
            move |(field_id, value): (&'static str, String)| {
                let template_id = active_id();
                values.with_mut(|all| {
                    let for_template = all.entry(template_id).or_default();
                    for_template.insert(field_id, value);
                });
            }
        };
        let activate_callback = use_callback(window, cx, {
            let active_id = active_id.clone();
            move |id: &'static str| active_id.set(id)
        });
        let fill_callback = use_callback(window, cx, {
            let change_value = change_value.clone();
            move |change: (&'static str, String)| change_value(change)
        });
        let reset_callback = use_callback(window, cx, {
            let active_id = active_id.clone();
            let query = query.clone();
            let values = values.clone();
            move |()| {
                active_id.set(first_id);
                query.set(String::new());
                values.set(seed_values());
            }
        });
        let kept = handle.actions;
        kept.set(Some(TemplatesActions {
            activate: activate_callback,
            fill: fill_callback,
            reset: reset_callback,
        }));
        let shown = vec![active_id()];
        let editors = use_presence_list(
            window,
            cx,
            &shown,
            |id: &&'static str| *id,
            PresenceMode::Sync,
        );
        let editor_rows = editors.rows();
        let all_values = values.cloned();
        div()
            .look(
                Look::new()
                    .container()
                    .bg(theme().card)
                    .ring(theme().hairline, theme().border)
                    .rounded(theme().radius_xl)
                    .p_4()
                    .shadow_css(&[BoxShadow::new(px(0.0), px(1.0), black().opacity(0.04))
                        .blur_radius(px(2.0))]),
            )
            .child(
                div()
                    .look(Look::new().grid().gap_4().at_container(px(576.0), |look| {
                        look.grid_columns(&[Track::Rem(13.0), Track::Fr(1.0)])
                            .gap_5()
                    }))
                    .child(TemplateList::new(active_id, query))
                    .children(editor_rows.into_iter().map(|row| {
                        EditorSlot::new(row.presence, handle)
                            .key(row.key)
                            .template_id(row.item)
                            .values(values_for(&all_values, row.item))
                            .on_value_change({
                                let change_value = change_value.clone();
                                move |change: (&'static str, String)| change_value(change)
                            })
                            .on_use({
                                let on_use = on_use.clone();
                                move |event| on_use.call(event)
                            })
                    })),
            )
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
        AutoplayStep::new(after, {
            let field_id = field_id;
            let templates = templates.clone();
            move || templates.act(|actions| actions.fill.call((field_id, prefix.clone())))
        })
    });
    steps.collect()
}

fn steps_of_round(round: usize, templates: PromptTemplatesHandle) -> Vec<AutoplayStep> {
    let fill = &DEMO_FILLS[round % DEMO_FILLS.len()];
    let template_id = fill.template_id;
    let mut steps = vec![AutoplayStep::new(1600.0, {
        let templates = templates.clone();
        move || {
            templates.act(|actions| actions.activate.call(template_id));
        }
    })];
    for blank in &fill.blanks {
        steps.extend(steps_of_blank(blank, templates));
    }
    let finish = (MORPH_HOLD_MS + DONE_HOLD_MS + 300) as f64;
    steps.extend([
        AutoplayStep::new(900.0, {
            let templates = templates.clone();
            move || templates.press()
        }),
        AutoplayStep::new(PRESS_LEAD, move || templates.use_prompt()),
        AutoplayStep::new(finish, hold),
    ]);
    steps
}

pub struct Prompt07 {
    key: Key,
}

component!(Prompt07);
ndekoui_gpui::default_new!(Prompt07);

#[allow(dead_code)]
impl Prompt07 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for Prompt07 {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let message = use_signal(window, cx, String::new);
        let round = use_signal(window, cx, || 0usize);
        let templates = use_templates_handle(window, cx);
        let steps = steps_of_round(round(), templates);
        let options = AutoplayOptions::new().loop_after(2400.0).on_reset({
            let message = message.clone();
            let templates = templates.clone();
            move || {
                templates.act(|actions| actions.reset.call(()));
                message.set(String::new());
                round.with_mut(|current| *current += 1);
            }
        });
        let autoplay = use_autoplay(window, cx, steps, options);
        let kept = use_kept_height(window, cx);
        let place_prompt = {
            let message = message.clone();
            move |prompt: String| {
                let note = format!("Prompt placed in the composer: {prompt}");
                message.set(note);
            }
        };
        let text = message.cloned();
        let spoken = spoken_unless(autoplay.is_autoplaying(), &text).to_string();

        div()
            .look(cn([
                Look::new()
                    .flex()
                    .w_full()
                    .max_w(rems(44.0))
                    .flex_col()
                    .gap_3(),
                Look::new().min_h(kept.min_height()),
            ]))
            .child(PromptTemplates::new(templates).on_use(place_prompt))
            .child(LiveRegion::new().message(spoken))
            .child(autoplay.probe())
            .child(kept.probe())
    }
}
