use dioxus::prelude::*;
use ndekoui_dioxus::icons::{TrashIcon, XIcon};
use ndekoui_dioxus::{cn, use_id};

use crate::components::ui::brand_tile::{BrandTile, BrandTileSize};
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::components::ui::chat_motion::Fold;
use crate::components::ui::input::Input;
use crate::components::ui::select::{
    ItemLabel, Select, SelectContent, SelectItem, SelectTrigger, SelectValue,
};
use crate::components::ui::textarea::Textarea;

use super::data::{
    Control, FieldId, FieldLook, OutputId, Step, StepKind, fields_of, kind_word_of, shown_name_of,
};
use super::graph::{Graph, OutputLine, Problem, ProblemField, output_lines_of};
use super::session::BuilderAction;
use super::step_tile::StepTile;

static NAME_LOOK: FieldLook = FieldLook {
    label: "Name",
    control: Control::Text,
    placeholder: "Name the step",
    choices: &[],
    missing_line: "Name the step",
};

/// The look of a row: the name of the step, or one of the fields of its kind.
fn look_of(kind: StepKind, field: Option<FieldId>) -> Option<&'static FieldLook> {
    let Some(field) = field else {
        return Some(&NAME_LOOK);
    };
    let specs = fields_of(kind);
    let spec = specs.iter().find(|spec| spec.id == field)?;
    Some(&spec.look)
}

fn described_by_of(is_missing: bool, hint_id: &str) -> Option<String> {
    if is_missing {
        return Some(hint_id.to_string());
    }
    None
}

/// The select holds nothing until a choice is made, so its placeholder shows.
fn chosen_of(value: &str) -> Option<String> {
    if value.is_empty() {
        return None;
    }
    Some(value.to_string())
}

fn is_missing_field(problems: &[Problem], field: ProblemField) -> bool {
    problems.iter().any(|problem| problem.field == Some(field))
}

fn choice_labels_of(look: &FieldLook) -> Vec<ItemLabel> {
    let labels = look
        .choices
        .iter()
        .map(|choice| ItemLabel::new(choice.value, choice.label));
    labels.collect()
}

/// A select of the choices of a field. Only a known choice changes the value.
fn choice_control(
    look: &'static FieldLook,
    value: &str,
    field_id: String,
    label_id: String,
    is_missing: bool,
    described_by: Option<String>,
    on_change: EventHandler<String>,
) -> Element {
    let change = move |next: Option<String>| {
        let Some(next) = next else {
            return;
        };
        let choice = look
            .choices
            .iter()
            .find(|candidate| candidate.value == next);
        if let Some(choice) = choice {
            on_change.call(choice.value.to_string());
        }
    };
    let items = look.choices.iter().map(|choice| {
        rsx! {
            SelectItem { key: "{choice.value}", value: choice.value,
                if let Some(brand) = choice.brand {
                    BrandTile { brand, size: BrandTileSize::Sm }
                }
                "{choice.label}"
            }
        }
    });
    rsx! {
        Select {
            items: choice_labels_of(look),
            value: chosen_of(value),
            on_value_change: change,
            SelectTrigger {
                id: field_id,
                aria_labelledby: label_id,
                aria_invalid: "{is_missing}",
                aria_describedby: described_by,
                SelectValue { placeholder: look.placeholder }
            }
            SelectContent { {items} }
        }
    }
}

/// One field of the step with its label. The hint of an empty field is the sentence the step
/// shows on the canvas. `field` is None for the name of the step.
#[component]
fn FieldRow(
    kind: StepKind,
    field: Option<FieldId>,
    value: String,
    is_missing: bool,
    on_change: EventHandler<String>,
) -> Element {
    let field_id = use_id();
    let label_id = use_id();
    let hint_id = use_id();
    let Some(look) = look_of(kind, field) else {
        return rsx! {};
    };
    let described_by = described_by_of(is_missing, &hint_id);
    let control = match look.control {
        Control::Text => rsx! {
            Input {
                id: field_id.clone(),
                value: value.clone(),
                autocomplete: "off",
                placeholder: look.placeholder,
                aria_invalid: "{is_missing}",
                aria_describedby: described_by.clone(),
                on_value_change: on_change,
            }
        },
        Control::Textarea => rsx! {
            Textarea {
                id: field_id.clone(),
                value: value.clone(),
                rows: "3",
                placeholder: look.placeholder,
                aria_invalid: "{is_missing}",
                aria_describedby: described_by.clone(),
                on_value_change: on_change,
            }
        },
        Control::Select => choice_control(
            look,
            &value,
            field_id.clone(),
            label_id.clone(),
            is_missing,
            described_by.clone(),
            on_change,
        ),
    };
    rsx! {
        div { class: "flex flex-col gap-1.5",
            label { id: label_id, r#for: field_id, class: "text-xs font-medium", "{look.label}" }
            {control}
            Fold { open: is_missing,
                p { id: hint_id, class: "text-destructive-ink text-xs", "{look.missing_line}" }
            }
        }
    }
}

fn open_word_of(must_lead: bool) -> &'static str {
    if must_lead {
        return "Not connected";
    }
    "The flow ends here"
}

fn open_tone_of(must_lead: bool) -> &'static str {
    if must_lead {
        return "text-warning-foreground";
    }
    "text-muted-foreground"
}

/// Both answers of a condition have to lead somewhere. Any other step may end the flow.
#[component]
fn LeadRow(line: OutputLine) -> Element {
    let must_lead = line.output != OutputId::Next;
    let target = line.target.as_ref();
    let target_name = target.map(|target| shown_name_of(target).to_string());
    let open_class = cn(&["min-w-0 truncate", open_tone_of(must_lead)]);
    let open_word = open_word_of(must_lead);
    rsx! {
        li { class: "flex items-center gap-2 text-xs",
            span { class: "text-muted-foreground w-8 shrink-0", "{line.word}" }
            if let Some(name) = target_name {
                span { class: "min-w-0 truncate font-medium", "{name}" }
            } else {
                span { class: open_class, "{open_word}" }
            }
        }
    }
}

/// What the selected step is set to and where it leads, to edit it. `problems` are the problems
/// of this step alone; `heading_id` names its heading, which takes the focus when it opens from
/// the keyboard.
#[component]
pub fn Inspector(
    step: Step,
    graph: Graph,
    problems: Vec<Problem>,
    heading_id: String,
    on_action: EventHandler<BuilderAction>,
    on_remove: EventHandler<&'static str>,
    on_close: EventHandler<()>,
) -> Element {
    let id = step.id;
    let kind = step.kind;
    let lines = output_lines_of(&graph, &step);
    let flow_problems = problems.iter().filter(|problem| problem.field.is_none());
    let flow_lines = flow_problems.map(|problem| problem.line.clone());
    let flow_lines: Vec<String> = flow_lines.collect();
    let has_flow_problems = !flow_lines.is_empty();
    let kind_word = kind_word_of(kind);
    let name = shown_name_of(&step).to_string();
    let is_name_missing = is_missing_field(&problems, ProblemField::Name);
    let rename = move |name: String| {
        let action = BuilderAction::Renamed { id, name };
        on_action.call(action);
    };
    let specs = fields_of(kind);
    let field_rows = specs.iter().map(|spec| {
        let field = spec.id;
        let value = step.value_of(field).to_string();
        let is_missing = is_missing_field(&problems, ProblemField::Value(field));
        let change = move |value: String| {
            let action = BuilderAction::FieldChanged { id, field, value };
            on_action.call(action);
        };
        rsx! {
            FieldRow {
                key: "{spec.look.label}",
                kind,
                field: Some(field),
                value,
                is_missing,
                on_change: change,
            }
        }
    });
    rsx! {
        div { class: "flex min-h-0 flex-1 flex-col gap-4",
            header { class: "flex items-center gap-2.5",
                StepTile { step: step.clone() }
                div { class: "flex min-w-0 flex-1 flex-col",
                    span { class: "text-muted-foreground text-[11px] leading-4", "{kind_word}" }
                    h2 {
                        id: heading_id,
                        tabindex: "-1",
                        "data-inspector-heading": "true",
                        class: "focus-visible:ring-ring/25 truncate rounded-sm text-sm leading-5 font-medium outline-none focus-visible:ring-[3px]",
                        "{name}"
                    }
                }
                Button {
                    r#type: "button",
                    variant: ButtonVariant::Ghost,
                    size: ButtonSize::IconSm,
                    aria_label: "Close the inspector",
                    onclick: move |_| on_close.call(()),
                    class: "text-muted-foreground",
                    XIcon {}
                }
            }
            div { class: "-mx-1 flex min-h-0 flex-1 flex-col gap-4 overflow-y-auto px-1 pb-1",
                if has_flow_problems {
                    ul { class: "bg-warning/10 text-warning-foreground flex flex-col gap-1 rounded-md px-2.5 py-2 text-xs",
                        for line in flow_lines {
                            li { key: "{line}", "{line}" }
                        }
                    }
                }
                FieldRow {
                    kind,
                    field: None,
                    value: step.name.clone(),
                    is_missing: is_name_missing,
                    on_change: rename,
                }
                {field_rows}
                div { class: "flex flex-col gap-1.5",
                    h3 { class: "text-xs font-medium", "Leads to" }
                    ul { class: "bg-foreground/[0.04] flex flex-col gap-1.5 rounded-md px-2.5 py-2",
                        for line in lines {
                            LeadRow { key: "{line.word}", line: line.clone() }
                        }
                    }
                }
            }
            footer {
                Button {
                    r#type: "button",
                    variant: ButtonVariant::Ghost,
                    size: ButtonSize::Sm,
                    onclick: move |_| on_remove.call(id),
                    class: "text-destructive-ink -ms-2",
                    TrashIcon {}
                    "Delete step"
                }
            }
        }
    }
}
