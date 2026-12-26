use leptos::ev;
use leptos::prelude::*;

use ndekoui_leptos::cn;
use ndekoui_leptos::icons::{PlusIcon, Trash2Icon};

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

use super::parts::panel::{ENTER, PanelCard, WELL};

const CODE: &str = "p-3 font-mono text-xs leading-relaxed whitespace-pre-wrap break-words";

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

#[component]
fn FieldLine(id: usize, fields: RwSignal<Vec<FieldRow>>) -> impl IntoView {
    let field = Memo::new(move |previous: Option<&FieldRow>| {
        let found = fields.with(|current| current.iter().find(|entry| entry.id == id).cloned());
        let kept = found.or_else(|| previous.cloned());
        kept.unwrap_or_else(|| blank_field(&[]))
    });
    let problem = move || fields.with(|current| name_problem_of(current, id));
    let name = Signal::derive(move || field.get().name);
    let picked = Signal::derive(move || Some(field.get().kind.to_string()));
    let is_required = Signal::derive(move || field.get().is_required);
    let change = move |next: FieldRow| {
        fields.update(|current| {
            for entry in current.iter_mut() {
                if entry.id == id {
                    *entry = next.clone();
                }
            }
        });
    };
    let rename = move |name: String| {
        change(FieldRow {
            name,
            ..field.get_untracked()
        });
    };
    let retype = move |next: Option<String>| {
        let name = next.unwrap_or_default();
        let kind = known_kind_of(&name);
        change(FieldRow {
            kind,
            ..field.get_untracked()
        });
    };
    let require = move |is_required: bool| {
        change(FieldRow {
            is_required,
            ..field.get_untracked()
        });
    };
    let remove =
        move |_: ev::MouseEvent| fields.update(|current| current.retain(|entry| entry.id != id));
    let options = move || {
        let options = KINDS
            .iter()
            .map(|kind| view! { <SelectItem value=*kind>{*kind}</SelectItem> });
        options.collect_view()
    };
    let problem_line = move || {
        let text = problem()?;
        Some(view! { <p class="text-destructive-ink pt-1 text-xs">{text}</p> })
    };
    view! {
        <div class=ENTER>
            <div class="flex flex-wrap items-center gap-2">
                <Input
                    value=name
                    class="min-w-0 flex-[1_1_8rem] font-mono"
                    attr:aria-label="Field name"
                    attr:aria-invalid=move || problem().is_some().to_string()
                    on_value_change=rename
                />
                <Select value=picked on_value_change=retype>
                    <SelectTrigger attr:aria-label="Kind of value" class="w-28">
                        <SelectValue />
                    </SelectTrigger>
                    <SelectContent>{options}</SelectContent>
                </Select>
                <Label class="text-xs font-normal">
                    <Checkbox checked=is_required on_checked_change=require />
                    "Required"
                </Label>
                <Button
                    size=ButtonSize::IconSm
                    variant=ButtonVariant::Ghost
                    attr:aria-label=move || format!("Remove {}", name.get())
                    on_click=remove
                >
                    <Trash2Icon />
                </Button>
            </div>
            {problem_line}
        </div>
    }
}

fn finding_view(finding: Finding) -> impl IntoView {
    view! {
        <li class=cn(&[ENTER, "bg-destructive/10 rounded-lg px-3 py-2 text-[13px]"])>
            <span class="font-mono text-xs font-medium">{finding.name}</span>
            " "
            {finding.message}
        </li>
    }
}

#[component]
pub fn AiStudio17() -> impl IntoView {
    let fields = RwSignal::new(starting_fields());
    let picked = RwSignal::new("second".to_string());
    let schema = Signal::derive(move || fields.with(|current| schema_of(current)));
    let reply = move || picked.with(|value| reply_of(value));
    let findings = Memo::new(move |_| fields.with(|current| findings_of(current, reply())));
    let count = move || findings.with(Vec::len);
    let variant = Signal::derive(move || verdict_variant_of(count()));
    let change_reply = move |next: String| picked.set(next);
    let add = move |_: ev::MouseEvent| {
        let field = fields.with_untracked(|current| blank_field(current));
        fields.update(|current| current.push(field));
    };

    view! {
        <PanelCard
            class="max-w-4xl"
            title="Shape of the reply"
            hint="Describe the fields you expect, then check replies against them."
            note="Simulated replies about fictional invoices."
        >
            <div class="grid gap-5 md:grid-cols-2">
                <div class="flex min-w-0 flex-col gap-3">
                    <Show when=move || fields.with(Vec::is_empty)>
                        <p class="text-muted-foreground py-6 text-center text-[13px]">
                            "No field yet. Any reply without extra fields passes."
                        </p>
                    </Show>
                    <For each=move || fields.get() key=|field| field.id let:field>
                        <FieldLine id=field.id fields=fields />
                    </For>
                    <Button variant=ButtonVariant::Outline class="self-start" on_click=add>
                        <PlusIcon />
                        "Add field"
                    </Button>
                    <div class=cn(&[WELL, "relative"])>
                        <pre class=CODE>{move || schema.get()}</pre>
                        <CopyButton
                            text=schema
                            label="Copy the schema"
                            class="absolute top-1.5 right-1.5"
                        />
                    </div>
                </div>
                <div class="flex min-w-0 flex-col gap-3">
                    <div class="flex flex-wrap items-center justify-between gap-2">
                        <Segments
                            value=picked
                            segments=reply_segments()
                            label="Reply to check"
                            on_value_change=change_reply
                        />
                        <Badge variant=variant>{move || verdict_of(count())}</Badge>
                    </div>
                    <pre class=cn(&[WELL, CODE])>{move || reply_text_of(reply())}</pre>
                    <ul aria-live="polite" class="flex flex-col gap-1.5">
                        <For
                            each=move || findings.get()
                            key=|finding| (finding.name.clone(), finding.message.clone())
                            children=finding_view
                        />
                    </ul>
                </div>
            </div>
        </PanelCard>
    }
}
