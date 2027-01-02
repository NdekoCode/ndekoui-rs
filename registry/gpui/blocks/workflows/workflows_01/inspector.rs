use gpui::{Empty, Role};
use ndekoui_gpui::html;
use ndekoui_gpui::icons::{TrashIcon, XIcon};
use ndekoui_gpui::prelude::*;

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

fn choice_control(
    look: &'static FieldLook,
    value: &str,
    field_id: String,
    _label_id: String,
    is_missing: bool,
    _described_by: Option<String>,
    on_change: EventHandler<String>,
) -> AnyElement {
    let change = {
        let look = look;
        move |next: Option<String>| {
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
        }
    };
    let items = look.choices.iter().map(|choice| {
        SelectItem::new()
            .key(choice.value)
            .value(choice.value)
            .when_some(choice.brand, |parent, brand| {
                parent.child(BrandTile::new().brand(brand).size(BrandTileSize::Sm))
            })
            .child(choice.label)
            .into_any_element()
    });
    Select::new()
        .items(choice_labels_of(look))
        .value(chosen_of(value))
        .on_value_change(change)
        .child(
            SelectTrigger::new()
                .id(field_id)
                .aria_invalid(is_missing)
                .child(SelectValue::new().placeholder(look.placeholder)),
        )
        .child(SelectContent::new().children(items))
        .into_any_element()
}

struct FieldRow {
    key: Key,
    kind: StepKind,
    field: Option<FieldId>,
    value: String,
    is_missing: bool,
    on_change: EventHandler<String>,
}

component!(FieldRow);

impl FieldRow {
    #[track_caller]
    pub fn new(kind: StepKind) -> Self {
        Self {
            key: Key::here(),
            kind,
            field: None,
            value: String::new(),
            is_missing: false,
            on_change: Callback::new(|_| {}),
        }
    }

    pub fn field(mut self, field: FieldId) -> Self {
        self.field = Some(field);
        self
    }

    pub fn value(mut self, value: impl Into<String>) -> Self {
        self.value = value.into();
        self
    }

    pub fn is_missing(mut self, is_missing: bool) -> Self {
        self.is_missing = is_missing;
        self
    }

    pub fn on_change(mut self, on_change: impl Fn(String) + 'static) -> Self {
        self.on_change = Callback::new(on_change);
        self
    }
}

impl RenderOnce for FieldRow {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            kind,
            field,
            value,
            is_missing,
            on_change,
            ..
        } = self;

        let field_id = use_id(window, cx);
        let label_id = use_id(window, cx);
        let hint_id = use_id(window, cx);
        let Some(look) = look_of(kind, field) else {
            return Empty.into_any_element();
        };
        let described_by = described_by_of(is_missing, &hint_id);
        let control = match look.control {
            Control::Text => Input::new()
                .id(field_id.clone())
                .value(value.clone())
                .placeholder(look.placeholder)
                .aria_invalid(is_missing)
                .on_value_change(move |event| on_change.call(event))
                .into_any_element(),
            Control::Textarea => Textarea::new()
                .id(field_id.clone())
                .value(value.clone())
                .rows(3)
                .placeholder(look.placeholder)
                .aria_invalid(is_missing)
                .on_value_change(move |event| on_change.call(event))
                .into_any_element(),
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
        div()
            .look(Look::new().flex().flex_col().gap_1p5())
            .child(
                html::label()
                    .look(
                        Look::new()
                            .text_xs()
                            .line_height(rems(1.0))
                            .font_weight(FontWeight::MEDIUM),
                    )
                    .id(label_id)
                    .r#for(field_id)
                    .child(look.label),
            )
            .child(control)
            .child(
                Fold::new().open(is_missing).child(
                    div()
                        .look(
                            Look::new()
                                .text_color(theme().destructive_ink)
                                .text_xs()
                                .line_height(rems(1.0)),
                        )
                        .child(look.missing_line),
                ),
            )
            .into_any_element()
    }
}

fn open_word_of(must_lead: bool) -> &'static str {
    if must_lead {
        return "Not connected";
    }
    "The flow ends here"
}

fn open_tone_of(must_lead: bool) -> Look {
    if must_lead {
        return Look::new().text_color(theme().warning_foreground);
    }
    Look::new().text_color(theme().muted_foreground)
}

struct LeadRow {
    key: Key,
    line: OutputLine,
}

component!(LeadRow);

impl LeadRow {
    #[track_caller]
    pub fn new(line: OutputLine) -> Self {
        Self {
            key: Key::here(),
            line,
        }
    }
}

impl RenderOnce for LeadRow {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self { line, .. } = self;

        let must_lead = line.output != OutputId::Next;
        let target = line.target.as_ref();
        let target_name = target.map(|target| shown_name_of(target).to_string());
        let open_look = cn([Look::new().min_w_0().truncate(), open_tone_of(must_lead)]);
        let open_word = open_word_of(must_lead);
        div()
            .look(
                Look::new()
                    .flex()
                    .items_center()
                    .gap_2()
                    .text_xs()
                    .line_height(rems(1.0)),
            )
            .child(
                div()
                    .look(
                        Look::new()
                            .text_color(theme().muted_foreground)
                            .w_8()
                            .flex_shrink_0(),
                    )
                    .child(line.word),
            )
            .map(|parent| {
                if let Some(name) = target_name {
                    return parent.child(
                        div()
                            .look(
                                Look::new()
                                    .min_w_0()
                                    .truncate()
                                    .font_weight(FontWeight::MEDIUM),
                            )
                            .child(name),
                    );
                }
                parent.child(div().look(open_look).child(open_word))
            })
    }
}

pub struct Inspector {
    key: Key,
    step: Step,
    graph: Graph,
    problems: Vec<Problem>,
    heading_id: String,
    on_action: EventHandler<BuilderAction>,
    on_remove: EventHandler<&'static str>,
    on_close: EventHandler<()>,
}

component!(Inspector);

#[allow(dead_code)]
impl Inspector {
    #[track_caller]
    pub fn new(step: Step, graph: Graph, problems: Vec<Problem>) -> Self {
        Self {
            key: Key::here(),
            step,
            graph,
            problems,
            heading_id: String::new(),
            on_action: Callback::new(|_| {}),
            on_remove: Callback::new(|_| {}),
            on_close: Callback::new(|_| {}),
        }
    }

    pub fn heading_id(mut self, heading_id: impl Into<String>) -> Self {
        self.heading_id = heading_id.into();
        self
    }

    pub fn on_action(mut self, on_action: impl Fn(BuilderAction) + 'static) -> Self {
        self.on_action = Callback::new(on_action);
        self
    }

    pub fn on_remove(mut self, on_remove: impl Fn(&'static str) + 'static) -> Self {
        self.on_remove = Callback::new(on_remove);
        self
    }

    pub fn on_close(mut self, on_close: impl Fn(()) + 'static) -> Self {
        self.on_close = Callback::new(on_close);
        self
    }
}

impl RenderOnce for Inspector {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self {
            step,
            graph,
            problems,
            heading_id,
            on_action,
            on_remove,
            on_close,
            ..
        } = self;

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
        let rename = {
            let id = id;
            let on_action = on_action.clone();
            move |name: String| {
                let action = BuilderAction::Renamed { id, name };
                on_action.call(action);
            }
        };
        let specs = fields_of(kind);
        let field_rows = specs.iter().map(|spec| {
            let field = spec.id;
            let value = step.value_of(field).to_string();
            let is_missing = is_missing_field(&problems, ProblemField::Value(field));
            let change = {
                let field = field.clone();
                let id = id;
                let on_action = on_action.clone();
                move |value: String| {
                    let action = BuilderAction::FieldChanged { id, field, value };
                    on_action.call(action);
                }
            };
            FieldRow::new(kind)
                .key(spec.look.label)
                .field(field)
                .value(value)
                .is_missing(is_missing)
                .on_change(change)
                .into_any_element()
        });
        div()
            .look(Look::new().flex().min_h_0().flex_1().flex_col().gap_4())
            .child(
                div()
                    .look(Look::new().flex().items_center().gap_2p5())
                    .child(StepTile::new(step.clone()))
                    .child(
                        div()
                            .look(Look::new().flex().min_w_0().flex_1().flex_col())
                            .child(
                                div()
                                    .look(
                                        Look::new()
                                            .text_color(theme().muted_foreground)
                                            .text_size(px(11.0))
                                            .line_height(rems(1.0)),
                                    )
                                    .child(kind_word),
                            )
                            .child(
                                html::tag()
                                    .look(
                                        Look::new()
                                            .truncate()
                                            .rounded(theme().radius_sm)
                                            .text_sm()
                                            .line_height(rems(1.25))
                                            .font_weight(FontWeight::MEDIUM)
                                            .focus_visible(|look| {
                                                look.ring(px(3.0), theme().ring.opacity(0.25))
                                            }),
                                    )
                                    .id(heading_id)
                                    .tabindex(-1)
                                    .data("inspector-heading", true)
                                    .child(name),
                            ),
                    )
                    .child(
                        Button::new()
                            .look(Look::new().text_color(theme().muted_foreground))
                            .r#type("button")
                            .variant(ButtonVariant::Ghost)
                            .size(ButtonSize::IconSm)
                            .aria_label("Close the inspector")
                            .on_click(move |_| on_close.call(()))
                            .child(XIcon::new()),
                    ),
            )
            .child(
                div()
                    .look(
                        Look::new()
                            .mx_neg_1()
                            .flex()
                            .min_h_0()
                            .flex_1()
                            .flex_col()
                            .gap_4()
                            .overflow_y_scroll()
                            .px_1()
                            .pb_1(),
                    )
                    .when(has_flow_problems, |parent| {
                        parent.child(
                            div()
                                .look(
                                    Look::new()
                                        .bg(theme().warning.opacity(0.1))
                                        .text_color(theme().warning_foreground)
                                        .flex()
                                        .flex_col()
                                        .gap_1()
                                        .rounded(theme().radius_md)
                                        .px_2p5()
                                        .py_2()
                                        .text_xs()
                                        .line_height(rems(1.0)),
                                )
                                .role(Role::List)
                                .children(
                                    flow_lines
                                        .into_iter()
                                        .map(|line| div().id(line.clone()).child(line)),
                                ),
                        )
                    })
                    .child(
                        FieldRow::new(kind)
                            .when_some(None, |parent, field| parent.field(field))
                            .value(step.name.clone())
                            .is_missing(is_name_missing)
                            .on_change(rename),
                    )
                    .children(field_rows)
                    .child(
                        div()
                            .look(Look::new().flex().flex_col().gap_1p5())
                            .child(
                                div()
                                    .look(
                                        Look::new()
                                            .text_xs()
                                            .line_height(rems(1.0))
                                            .font_weight(FontWeight::MEDIUM),
                                    )
                                    .child("Leads to"),
                            )
                            .child(
                                div()
                                    .look(
                                        Look::new()
                                            .bg(theme().foreground.opacity(0.04))
                                            .flex()
                                            .flex_col()
                                            .gap_1p5()
                                            .rounded(theme().radius_md)
                                            .px_2p5()
                                            .py_2(),
                                    )
                                    .role(Role::List)
                                    .children(
                                        lines
                                            .into_iter()
                                            .map(|line| LeadRow::new(line.clone()).key(line.word)),
                                    ),
                            ),
                    ),
            )
            .child(
                div().child(
                    Button::new()
                        .look(Look::new().text_color(theme().destructive_ink).ml_neg_2())
                        .r#type("button")
                        .variant(ButtonVariant::Ghost)
                        .size(ButtonSize::Sm)
                        .on_click(move |_| on_remove.call(id))
                        .child(TrashIcon::new())
                        .child("Delete step"),
                ),
            )
    }
}
