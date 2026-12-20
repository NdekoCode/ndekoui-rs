use leptos::ev;
use leptos::prelude::*;
use ndekoui_leptos::icons::{TrashIcon, XIcon};
use ndekoui_leptos::{cn, use_id};

use crate::components::ui::brand_tile::{BrandTile, BrandTileSize};
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::components::ui::chat_motion::Fold;
use crate::components::ui::input::Input;
use crate::components::ui::select::{
    ItemLabel, Select, SelectContent, SelectItem, SelectTrigger, SelectValue,
};
use crate::components::ui::textarea::Textarea;

use super::data::{
    Choice, Control, FieldLook, FieldSpec, OutputId, Step, StepKind, fields_of, kind_word_of,
    shown_name_of,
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

fn flow_problems_of(problems: &[Problem]) -> Vec<Problem> {
    let flow = problems.iter().filter(|problem| problem.field.is_none());
    flow.cloned().collect()
}

fn item_labels_of(choices: &'static [Choice]) -> Vec<ItemLabel> {
    let labels = choices
        .iter()
        .map(|choice| ItemLabel::new(choice.value.to_string(), choice.label));
    labels.collect()
}

fn choice_item_of(choice: &'static Choice) -> impl IntoView + use<> {
    let tile = choice
        .brand
        .map(|brand| view! { <BrandTile brand=brand size=BrandTileSize::Sm /> });
    view! {
        <SelectItem value=choice.value>
            {tile}
            {choice.label}
        </SelectItem>
    }
}

#[component]
fn ChoiceControl(
    look: &'static FieldLook,
    value: Signal<String>,
    field_id: String,
    label_id: String,
    is_missing: Signal<bool>,
    described_by: Signal<Option<String>>,
    on_change: Callback<String>,
) -> impl IntoView {
    let choices = look.choices;
    let chosen = Signal::derive(move || value.with(|value| chosen_of(value)));
    let change = move |next: Option<String>| {
        let Some(next) = next else {
            return;
        };
        let found = choices.iter().find(|candidate| candidate.value == next);
        if let Some(choice) = found {
            on_change.run(choice.value.to_string());
        }
    };
    let invalid = move || is_missing.get().to_string();
    let describing = move || described_by.get();
    // The list draws its items again each time it opens.
    let items = move || {
        let items = choices.iter().map(choice_item_of);
        items.collect_view()
    };
    view! {
        <Select items=item_labels_of(choices) value=chosen on_value_change=change>
            <SelectTrigger
                id=field_id
                attr:aria-labelledby=label_id
                attr:aria-invalid=invalid
                attr:aria-describedby=describing
            >
                <SelectValue placeholder=look.placeholder />
            </SelectTrigger>
            <SelectContent>{items}</SelectContent>
        </Select>
    }
}

/// The hint of an empty field is the sentence the step shows on the canvas.
#[component]
fn FieldRow(
    look: &'static FieldLook,
    #[prop(into)] value: Signal<String>,
    #[prop(into)] is_missing: Signal<bool>,
    on_change: Callback<String>,
) -> impl IntoView {
    let field_id = use_id();
    let label_id = use_id();
    let hint_id = use_id();
    let described_by = {
        let hint_id = hint_id.clone();
        Signal::derive(move || described_by_of(is_missing.get(), &hint_id))
    };
    let invalid = move || is_missing.get().to_string();
    let describing = move || described_by.get();
    let control = match look.control {
        Control::Text => view! {
            <Input
                id=field_id.clone()
                value=value
                on_value_change=on_change
                aria_describedby=described_by
                attr:autocomplete="off"
                attr:placeholder=look.placeholder
                attr:aria-invalid=invalid
            />
        }
        .into_any(),
        Control::Textarea => view! {
            <Textarea
                value=value
                on_value_change=on_change
                attr:id=field_id.clone()
                attr:rows="3"
                attr:placeholder=look.placeholder
                attr:aria-invalid=invalid
                attr:aria-describedby=describing
            />
        }
        .into_any(),
        Control::Select => view! {
            <ChoiceControl
                look=look
                value=value
                field_id=field_id.clone()
                label_id=label_id.clone()
                is_missing=is_missing
                described_by=described_by
                on_change=on_change
            />
        }
        .into_any(),
    };
    view! {
        <div class="flex flex-col gap-1.5">
            <label id=label_id for=field_id class="text-xs font-medium">
                {look.label}
            </label>
            {control}
            <Fold open=is_missing>
                <p id=hint_id class="text-destructive-ink text-xs">
                    {look.missing_line}
                </p>
            </Fold>
        </div>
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
fn lead_row_of(line: OutputLine) -> impl IntoView {
    let must_lead = line.output != OutputId::Next;
    let Some(target) = line.target else {
        let open_class = cn(&["min-w-0 truncate", open_tone_of(must_lead)]);
        return view! {
            <li class="flex items-center gap-2 text-xs">
                <span class="text-muted-foreground w-8 shrink-0">{line.word}</span>
                <span class=open_class>{open_word_of(must_lead)}</span>
            </li>
        }
        .into_any();
    };
    let name = shown_name_of(&target).to_string();
    view! {
        <li class="flex items-center gap-2 text-xs">
            <span class="text-muted-foreground w-8 shrink-0">{line.word}</span>
            <span class="min-w-0 truncate font-medium">{name}</span>
        </li>
    }
    .into_any()
}

fn problem_line_of(problem: Problem) -> impl IntoView {
    view! { <li>{problem.line}</li> }
}

/// The rows of the fields a kind of step has. They are built once for each kind, and follow the
/// step they show.
fn field_rows_of(
    kind: StepKind,
    step: Signal<Step>,
    problems: Signal<Vec<Problem>>,
    on_action: Callback<BuilderAction>,
) -> impl IntoView {
    let specs = fields_of(kind);
    let rows = specs.iter().map(move |spec: &'static FieldSpec| {
        let field = spec.id;
        let value = Signal::derive(move || step.with(|step| step.value_of(field).to_string()));
        let problem_field = ProblemField::Value(field);
        let is_missing = Signal::derive(move || {
            problems.with(|problems| is_missing_field(problems, problem_field))
        });
        let change = Callback::new(move |value: String| {
            let id = step.with_untracked(|step| step.id);
            on_action.run(BuilderAction::FieldChanged { id, field, value });
        });
        view! { <FieldRow look=&spec.look value=value is_missing=is_missing on_change=change /> }
    });
    rows.collect_view()
}

/// The inspector of the step the canvas opened: its name and fields, the flow problems that
/// concern it, where its ways out lead, and the button that deletes it. `problems` are the
/// problems of this step alone.
#[component]
pub fn Inspector(
    #[prop(into)] step: Signal<Step>,
    #[prop(into)] graph: Signal<Graph>,
    #[prop(into)] problems: Signal<Vec<Problem>>,
    heading_id: String,
    on_action: Callback<BuilderAction>,
    on_remove: Callback<&'static str>,
    on_close: Callback<()>,
) -> impl IntoView {
    let lines = Memo::new(move |_| {
        let current = step.get();
        graph.with(|graph| output_lines_of(graph, &current))
    });
    let flow_problems = Memo::new(move |_| problems.with(|problems| flow_problems_of(problems)));
    let has_flow_problems = move || flow_problems.with(|problems| !problems.is_empty());
    let kind = Memo::new(move |_| step.with(|step| step.kind));
    let kind_word = move || kind_word_of(kind.get());
    let name = move || step.with(|step| shown_name_of(step).to_string());
    let step_name = Signal::derive(move || step.with(|step| step.name.clone()));
    let is_name_missing = Signal::derive(move || {
        problems.with(|problems| is_missing_field(problems, ProblemField::Name))
    });
    let rename = Callback::new(move |name: String| {
        let id = step.with_untracked(|step| step.id);
        on_action.run(BuilderAction::Renamed { id, name });
    });
    let field_rows = move || field_rows_of(kind.get(), step, problems, on_action);
    let problem_lines = move || {
        let lines = flow_problems.get().into_iter().map(problem_line_of);
        lines.collect_view()
    };
    let lead_rows = move || {
        let rows = lines.get().into_iter().map(lead_row_of);
        rows.collect_view()
    };
    let remove = move |_: ev::MouseEvent| {
        let id = step.with_untracked(|step| step.id);
        on_remove.run(id);
    };
    view! {
        <div class="flex min-h-0 flex-1 flex-col gap-4">
            <header class="flex items-center gap-2.5">
                <StepTile step=step />
                <div class="flex min-w-0 flex-1 flex-col">
                    <span class="text-muted-foreground text-[11px] leading-4">{kind_word}</span>
                    <h2
                        id=heading_id
                        tabindex="-1"
                        data-inspector-heading="true"
                        class="focus-visible:ring-ring/25 truncate rounded-sm text-sm leading-5 font-medium outline-none focus-visible:ring-[3px]"
                    >
                        {name}
                    </h2>
                </div>
                <Button
                    r#type="button"
                    variant=ButtonVariant::Ghost
                    size=ButtonSize::IconSm
                    on_click=move |_| on_close.run(())
                    class="text-muted-foreground"
                    attr:aria-label="Close the inspector"
                >
                    <XIcon />
                </Button>
            </header>
            <div class="-mx-1 flex min-h-0 flex-1 flex-col gap-4 overflow-y-auto px-1 pb-1">
                <Show when=has_flow_problems>
                    <ul class="bg-warning/10 text-warning-foreground flex flex-col gap-1 rounded-md px-2.5 py-2 text-xs">
                        {problem_lines}
                    </ul>
                </Show>
                <FieldRow
                    look=&NAME_LOOK
                    value=step_name
                    is_missing=is_name_missing
                    on_change=rename
                />
                {field_rows}
                <div class="flex flex-col gap-1.5">
                    <h3 class="text-xs font-medium">"Leads to"</h3>
                    <ul class="bg-foreground/[0.04] flex flex-col gap-1.5 rounded-md px-2.5 py-2">
                        {lead_rows}
                    </ul>
                </div>
            </div>
            <footer>
                <Button
                    r#type="button"
                    variant=ButtonVariant::Ghost
                    size=ButtonSize::Sm
                    on_click=remove
                    class="text-destructive-ink -ms-2"
                >
                    <TrashIcon />
                    "Delete step"
                </Button>
            </footer>
        </div>
    }
}
