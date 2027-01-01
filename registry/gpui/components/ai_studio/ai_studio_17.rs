use gpui::Role;
use ndekoui_gpui::icons::{PlusIcon, Trash2Icon};
use ndekoui_gpui::prelude::*;

use crate::components::lib::words::count_of;
use crate::components::ui::badge::{Badge, BadgeVariant};
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::components::ui::checkbox::Checkbox;
use crate::components::ui::copy_button::CopyButton;
use crate::components::ui::input::Input;
use crate::components::ui::label::Label;
use crate::components::ui::segments::{Segment, Segments};
use crate::components::ui::select::{
    Select, SelectContent, SelectItem, SelectTrigger, SelectValue,
};

use super::parts::panel::{PanelCard, enter_look, well_look};

fn code_look() -> Look {
    Look::new()
        .p_3()
        .font_family(MONO)
        .text_xs()
        .line_height(relative(1.625))
        .whitespace_normal()
}

const KINDS: [&str; 3] = ["text", "number", "yes or no"];

#[derive(Clone, PartialEq)]
struct FieldRow {
    id: usize,
    name: String,
    kind: &'static str,
    is_required: bool,
}

struct Reply {
    value: &'static str,
    label: &'static str,
    entries: &'static [(&'static str, &'static str, &'static str)],
}

static REPLIES: [Reply; 3] = [
    Reply {
        value: "first",
        label: "Reply 1",
        entries: &[
            ("supplier", "text", "\"Nordlys Paper\""),
            ("total", "number", "184.5"),
            ("is_paid", "yes or no", "false"),
        ],
    },
    Reply {
        value: "second",
        label: "Reply 2",
        entries: &[
            ("supplier", "text", "\"Oak and Pine\""),
            ("total", "text", "\"92 dollars\""),
            ("is_paid", "yes or no", "true"),
        ],
    },
    Reply {
        value: "third",
        label: "Reply 3",
        entries: &[
            ("total", "number", "40"),
            ("is_paid", "yes or no", "true"),
            ("mood", "text", "\"cheerful\""),
        ],
    },
];

#[derive(Clone, PartialEq)]
struct Finding {
    name: String,
    message: String,
}

fn starting_fields() -> Vec<FieldRow> {
    vec![
        FieldRow {
            id: 0,
            name: "supplier".to_string(),
            kind: "text",
            is_required: true,
        },
        FieldRow {
            id: 1,
            name: "total".to_string(),
            kind: "number",
            is_required: true,
        },
        FieldRow {
            id: 2,
            name: "is_paid".to_string(),
            kind: "yes or no",
            is_required: false,
        },
    ]
}

fn next_id_of(fields: &[FieldRow]) -> usize {
    let highest = fields.iter().map(|field| field.id).max();
    match highest {
        Some(highest) => highest + 1,
        None => 0,
    }
}

fn blank_field(fields: &[FieldRow]) -> FieldRow {
    let id = next_id_of(fields);
    FieldRow {
        id,
        name: format!("field_{id}"),
        kind: "text",
        is_required: false,
    }
}

fn known_kind_of(name: &str) -> &'static str {
    let found = KINDS.iter().find(|kind| **kind == name);
    found.copied().unwrap_or("text")
}

fn json_kind_of(kind: &str) -> &'static str {
    match kind {
        "number" => "number",
        "yes or no" => "boolean",
        _ => "string",
    }
}

fn name_problem_of(fields: &[FieldRow], id: usize) -> Option<&'static str> {
    let field = fields.iter().find(|field| field.id == id)?;
    let name = field.name.as_str();
    if name.is_empty() {
        return Some("Give the field a name");
    }
    let is_plain = name
        .chars()
        .all(|letter| letter.is_ascii_alphanumeric() || letter == '_');
    if !is_plain {
        return Some("Use letters, numbers and _");
    }
    let same = fields.iter().filter(|other| other.name == name).count();
    if same > 1 {
        return Some("This name is already used");
    }
    None
}

fn quoted(text: &str) -> String {
    format!("\"{text}\"")
}

fn schema_of(fields: &[FieldRow]) -> String {
    let mut properties = Vec::new();
    let mut required = Vec::new();
    for field in fields {
        let name = quoted(&field.name);
        let kind = quoted(json_kind_of(field.kind));
        properties.push(format!("    {name}: {{ \"type\": {kind} }}"));
        if field.is_required {
            required.push(name);
        }
    }
    let properties = properties.join(",\n");
    let required = required.join(", ");
    format!(
        "{{\n  \"type\": \"object\",\n  \"properties\": {{\n{properties}\n  }},\n  \"required\": [{required}]\n}}"
    )
}

fn reply_of(value: &str) -> &'static Reply {
    let found = REPLIES.iter().find(|reply| reply.value == value);
    found.unwrap_or(&REPLIES[0])
}

fn reply_text_of(reply: &Reply) -> String {
    let mut lines = Vec::new();
    for (name, _, value) in reply.entries {
        lines.push(format!("  \"{name}\": {value}"));
    }
    let lines = lines.join(",\n");
    format!("{{\n{lines}\n}}")
}

fn findings_of(fields: &[FieldRow], reply: &Reply) -> Vec<Finding> {
    let mut findings = Vec::new();
    for field in fields {
        let found = reply.entries.iter().find(|entry| entry.0 == field.name);
        let message = match found {
            None if field.is_required => "is required and missing".to_string(),
            None => continue,
            Some(entry) if entry.1 == field.kind => continue,
            Some(entry) => format!("should be {}, the reply has {}", field.kind, entry.1),
        };
        findings.push(Finding {
            name: field.name.clone(),
            message,
        });
    }
    for entry in reply.entries {
        let is_known = fields.iter().any(|field| field.name == entry.0);
        if !is_known {
            findings.push(Finding {
                name: entry.0.to_string(),
                message: "is not in the schema".to_string(),
            });
        }
    }
    findings
}

fn verdict_of(count: usize) -> String {
    if count == 0 {
        return "Matches the schema".to_string();
    }
    count_of(count, "problem", None)
}

fn verdict_variant_of(count: usize) -> BadgeVariant {
    if count == 0 {
        return BadgeVariant::Success;
    }
    BadgeVariant::Destructive
}

fn reply_segments() -> Vec<Segment> {
    let replies = REPLIES.iter();
    replies
        .map(|reply| Segment::new(reply.value, reply.label))
        .collect()
}

struct FieldLine {
    key: Key,
    field: FieldRow,
    problem: Option<&'static str>,
    on_change: EventHandler<FieldRow>,
    on_remove: EventHandler<usize>,
}

component!(FieldLine);

impl FieldLine {
    #[track_caller]
    pub fn new(field: FieldRow) -> Self {
        Self {
            key: Key::here(),
            field,
            problem: None,
            on_change: Callback::new(|_| {}),
            on_remove: Callback::new(|_| {}),
        }
    }

    pub fn problem(mut self, problem: &'static str) -> Self {
        self.problem = Some(problem);
        self
    }

    pub fn on_change(mut self, on_change: impl Fn(FieldRow) + 'static) -> Self {
        self.on_change = Callback::new(on_change);
        self
    }

    pub fn on_remove(mut self, on_remove: impl Fn(usize) + 'static) -> Self {
        self.on_remove = Callback::new(on_remove);
        self
    }
}

impl RenderOnce for FieldLine {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self {
            field,
            problem,
            on_change,
            on_remove,
            ..
        } = self;

        let id = field.id;
        let renamed = field.clone();
        let retyped = field.clone();
        let required = field.clone();
        let has_problem = problem.is_some();
        div()
            .look(enter_look())
            .child(
                div()
                    .look(Look::new().flex().flex_wrap().items_center().gap_2())
                    .child(
                        Input::new()
                            .look(
                                Look::new()
                                    .min_w_0()
                                    .flex_grow(1.0)
                                    .flex_shrink(1.0)
                                    .flex_basis(rems(8.0))
                                    .font_family(MONO),
                            )
                            .value(field.name.clone())
                            .aria_label("Field name")
                            .aria_invalid(has_problem)
                            .on_value_change({
                                let on_change = on_change.clone();
                                move |name: String| {
                                    let next = FieldRow {
                                        name,
                                        ..renamed.clone()
                                    };
                                    on_change.call(next);
                                }
                            }),
                    )
                    .child(
                        Select::new()
                            .value(Some(field.kind.to_string()))
                            .on_value_change({
                                let on_change = on_change.clone();
                                move |next: Option<String>| {
                                    let name = next.unwrap_or_default();
                                    let kind = known_kind_of(&name);
                                    let next = FieldRow {
                                        kind,
                                        ..retyped.clone()
                                    };
                                    on_change.call(next);
                                }
                            })
                            .child(
                                SelectTrigger::new()
                                    .look(Look::new().w(rems(7.0)))
                                    .aria_label("Kind of value")
                                    .child(SelectValue::new()),
                            )
                            .child(SelectContent::new().children(
                                KINDS.into_iter().map(|kind| {
                                    SelectItem::new().key(kind).value(kind).child(kind)
                                }),
                            )),
                    )
                    .child(
                        Label::new()
                            .look(
                                Look::new()
                                    .text_xs()
                                    .line_height(rems(1.0))
                                    .font_weight(FontWeight::NORMAL),
                            )
                            .child(
                                Checkbox::new()
                                    .checked(field.is_required)
                                    .on_checked_change(move |is_required: bool| {
                                        let next = FieldRow {
                                            is_required,
                                            ..required.clone()
                                        };
                                        on_change.call(next);
                                    }),
                            )
                            .child("Required"),
                    )
                    .child(
                        Button::new()
                            .size(ButtonSize::IconSm)
                            .variant(ButtonVariant::Ghost)
                            .aria_label(format!("Remove {}", field.name))
                            .on_click(move |_| on_remove.call(id))
                            .child(Trash2Icon::new()),
                    ),
            )
            .when_some(problem, |parent, problem| {
                parent.child(
                    div()
                        .look(
                            Look::new()
                                .text_color(theme().destructive_ink)
                                .pt_1()
                                .text_xs()
                                .line_height(rems(1.0)),
                        )
                        .child(problem),
                )
            })
    }
}

pub struct AiStudio17 {
    key: Key,
}

component!(AiStudio17);
ndekoui_gpui::default_new!(AiStudio17);

#[allow(dead_code)]
impl AiStudio17 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for AiStudio17 {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let fields = use_signal(window, cx, starting_fields);
        let picked = use_signal(window, cx, || "second".to_string());
        let current = fields();
        let schema = schema_of(&current);
        let reply = reply_of(&picked.read());
        let findings = findings_of(&current, reply);
        let change = {
            let fields = fields.clone();
            move |next: FieldRow| {
                for field in fields.write().iter_mut() {
                    if field.id == next.id {
                        *field = next.clone();
                    }
                }
            }
        };
        let remove = {
            let fields = fields.clone();
            move |id: usize| fields.write().retain(|field| field.id != id)
        };
        let add = move |_| {
            let field = blank_field(&fields.peek());
            fields.write().push(field);
        };

        PanelCard::new()
            .look(Look::new().max_w(rems(56.0)))
            .title("Shape of the reply")
            .hint("Describe the fields you expect, then check replies against them.")
            .note("Simulated replies about fictional invoices.")
            .child(
                div()
                    .look(Look::new().grid().gap_5().md(|look| look.grid_cols(2)))
                    .child(
                        div()
                            .look(Look::new().flex().min_w_0().flex_col().gap_3())
                            .when(current.is_empty(), |parent| {
                                parent.child(
                                    div()
                                        .look(
                                            Look::new()
                                                .text_color(theme().muted_foreground)
                                                .py_6()
                                                .text_center()
                                                .text_size(px(13.0)),
                                        )
                                        .child(
                                            "No field yet. Any reply without extra fields passes.",
                                        ),
                                )
                            })
                            .children(current.iter().cloned().map(|field| {
                                FieldLine::new(field.clone())
                                    .key(field.id)
                                    .when_some(
                                        name_problem_of(&current, field.id),
                                        |parent, problem| parent.problem(problem),
                                    )
                                    .on_change(change)
                                    .on_remove(remove)
                            }))
                            .child(
                                Button::new()
                                    .look(Look::new().self_start())
                                    .variant(ButtonVariant::Outline)
                                    .on_click(add)
                                    .child(PlusIcon::new())
                                    .child("Add field"),
                            )
                            .child(
                                div()
                                    .look(cn([well_look(), Look::new().relative()]))
                                    .child(
                                        div()
                                            .look(cn([Look::new().font_family(MONO), code_look()]))
                                            .child(schema.clone()),
                                    )
                                    .child(
                                        CopyButton::new()
                                            .look(Look::new().absolute().top_1p5().right_1p5())
                                            .text(schema.clone())
                                            .label("Copy the schema"),
                                    ),
                            ),
                    )
                    .child(
                        div()
                            .look(Look::new().flex().min_w_0().flex_col().gap_3())
                            .child(
                                div()
                                    .look(
                                        Look::new()
                                            .flex()
                                            .flex_wrap()
                                            .items_center()
                                            .justify_between()
                                            .gap_2(),
                                    )
                                    .child(
                                        Segments::new()
                                            .value(picked())
                                            .segments(reply_segments())
                                            .label("Reply to check")
                                            .on_value_change(move |next: String| picked.set(next)),
                                    )
                                    .child(
                                        Badge::new()
                                            .variant(verdict_variant_of(findings.len()))
                                            .child(verdict_of(findings.len())),
                                    ),
                            )
                            .child(
                                div()
                                    .look(cn([
                                        Look::new().font_family(MONO),
                                        cn([well_look(), code_look()]),
                                    ]))
                                    .child(reply_text_of(reply)),
                            )
                            .child(
                                div()
                                    .look(Look::new().flex().flex_col().gap_1p5())
                                    .role(Role::List)
                                    .children(findings.iter().map(|finding| {
                                        div()
                                            .id(finding.name.clone())
                                            .look(cn([
                                                enter_look(),
                                                Look::new()
                                                    .bg(theme().destructive.opacity(0.1))
                                                    .rounded(theme().radius_lg)
                                                    .px_3()
                                                    .py_2()
                                                    .text_size(px(13.0)),
                                            ]))
                                            .child(
                                                div()
                                                    .look(
                                                        Look::new()
                                                            .font_family(MONO)
                                                            .text_xs()
                                                            .line_height(rems(1.0))
                                                            .font_weight(FontWeight::MEDIUM),
                                                    )
                                                    .child(finding.name.clone()),
                                            )
                                            .child(format!(" {}", finding.message))
                                    })),
                            ),
                    ),
            )
    }
}
