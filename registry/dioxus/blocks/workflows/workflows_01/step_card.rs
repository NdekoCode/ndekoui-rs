use dioxus::prelude::*;
use ndekoui_dioxus::cn;
use ndekoui_dioxus::icons::{EllipsisIcon, TrashIcon, TriangleAlertIcon};
use ndekoui_dioxus::position::Align;

use crate::components::ui::button::{ButtonSize, ButtonVariant, button_variants};
use crate::components::ui::dropdown_menu::{
    DropdownMenu, DropdownMenuContent, DropdownMenuItem, DropdownMenuItemVariant,
    DropdownMenuLabel, DropdownMenuRadioGroup, DropdownMenuRadioItem, DropdownMenuSeparator,
    DropdownMenuTrigger,
};

use super::data::{OutputId, Step, choice_of, fields_of, kind_word_of, shown_name_of};
use super::graph::{Graph, OutputLine, Problem, output_lines_of, targets_of};
use super::layout::{Point, StepPlace};
use super::session::BuilderAction;
use super::step_tile::StepTile;

/// What a held wire makes of a step: where it leaves, a step it may land on, the one it is over,
/// or one it cannot reach.
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Aim {
    Idle,
    Source,
    Open,
    Aimed,
    Closed,
}

const CARD: &str = "bg-card hairline-ring ring-border flex size-full cursor-pointer items-center gap-2.5 rounded-xl p-2.5 text-start shadow-[0_1px_2px_rgb(0_0_0/0.04)] outline-none transition-[box-shadow,opacity] duration-150 hover:ring-foreground/25 focus-visible:ring-ring focus-visible:ring-offset-background focus-visible:ring-2 focus-visible:ring-offset-2";

const PLACE: &str =
    "absolute top-0 left-0 transition-transform duration-150 ease-(--ease-out-strong)";

const PORT: &str = "group/port absolute top-0 left-0 flex size-6 items-center justify-center";

const DOT: &str = "hairline-ring size-2.5 rounded-full transition-[scale,background-color,box-shadow] duration-150 ease-(--ease-out-strong)";

const DOT_HOVER: &str = "group-hover/port:ring-primary group-hover/port:scale-125";

const DOT_FREE: &str = "bg-card ring-foreground/30";

const DOT_WIRED: &str = "bg-foreground/45 ring-transparent";

const DOT_OPEN: &str = "bg-card ring-primary scale-125 ring-2";

const DOT_HELD: &str = "bg-primary ring-primary scale-150";

const NOTHING: &str = "nothing";

const MENU_TRIGGER: &str = "text-muted-foreground absolute top-1 right-1 size-6";

fn aim_class_of(aim: Aim) -> &'static str {
    match aim {
        Aim::Idle => "",
        Aim::Source => "",
        Aim::Open => "ring-primary/45 ring-2",
        Aim::Aimed => "ring-primary ring-2",
        Aim::Closed => "opacity-45",
    }
}

fn resting_ring_of(is_resting_selected: bool) -> &'static str {
    if is_resting_selected {
        return "ring-primary/60 ring-2";
    }
    ""
}

fn lifted_look_of(is_lifted: bool) -> &'static str {
    if is_lifted {
        return "cursor-grabbing shadow-lg shadow-black/10";
    }
    ""
}

fn lifted_layer_of(is_lifted: bool) -> &'static str {
    if is_lifted {
        return "z-10";
    }
    ""
}

/// Stripe · Account created: what the step is set to, in one line.
fn detail_of(step: &Step) -> String {
    let mut parts: Vec<&str> = Vec::new();
    for spec in fields_of(step.kind) {
        let value = step.value_of(spec.id);
        let choice = choice_of(&spec.look, value);
        let label = choice.map_or(value, |choice| choice.label);
        if !label.is_empty() {
            parts.push(label);
        }
    }
    parts.join(" · ")
}

fn lead_word_of(line: &OutputLine) -> String {
    if let Some(target) = &line.target {
        let name = shown_name_of(target);
        return format!("{} leads to {name}", line.word);
    }
    if line.output == OutputId::Next {
        return "The flow ends here".to_string();
    }
    format!("{} leads nowhere", line.word)
}

fn problems_word_of(problems: &[Problem]) -> String {
    let lines = problems.iter().map(|problem| problem.line.as_str());
    let lines: Vec<&str> = lines.collect();
    let Some(first) = lines.first() else {
        return String::new();
    };
    if lines.len() == 1 {
        return format!("1 problem: {first}.");
    }
    let joined = lines.join(", ");
    format!("{} problems: {joined}.", lines.len())
}

/// The step said in full, since its place and its wires are only drawn.
fn spoken_of(step: &Step, lines: &[OutputLine], problems: &[Problem]) -> String {
    let leads = lines.iter().map(lead_word_of);
    let leads: Vec<String> = leads.collect();
    let kind = kind_word_of(step.kind);
    let name = shown_name_of(step);
    let joined = leads.join(". ");
    let problems_word = problems_word_of(problems);
    format!("{kind}: {name}. {joined}. {problems_word}")
}

fn connect_label_of(line: &OutputLine) -> String {
    if line.output == OutputId::Next {
        return "Connect to".to_string();
    }
    let word = line.word.to_lowercase();
    format!("If {word}, connect to")
}

fn picked_of(line: &OutputLine) -> String {
    let Some(target) = &line.target else {
        return NOTHING.to_string();
    };
    target.id.to_string()
}

fn input_dot_of(aim: Aim, is_reached: bool) -> &'static str {
    if aim == Aim::Aimed {
        return DOT_HELD;
    }
    if aim == Aim::Open {
        return DOT_OPEN;
    }
    if is_reached {
        return DOT_WIRED;
    }
    DOT_FREE
}

fn output_dot_of(is_held: bool, is_wired: bool) -> &'static str {
    if is_held {
        return DOT_HELD;
    }
    if is_wired {
        return DOT_WIRED;
    }
    DOT_FREE
}

/// A port sits on the edge of its card, in a square large enough for a finger.
fn port_style_of(port: Point, place: &StepPlace) -> String {
    let x = port.x - place.rect.x - 12.0;
    let y = port.y - place.rect.y - 12.0;
    format!("transform:translate({x}px, {y}px)")
}

fn card_style_of(place: &StepPlace) -> String {
    let rect = place.rect;
    format!(
        "width:{}px;height:{}px;transform:translate({}px, {}px)",
        rect.width, rect.height, rect.x, rect.y
    )
}

/// What choosing `next` in the menu of an output does: a wire to that step, or none for Nothing.
fn connect_action_of(
    from: &'static str,
    output: OutputId,
    target_ids: &[&'static str],
    next: &str,
) -> BuilderAction {
    let found = target_ids.iter().find(|id| **id == next);
    let Some(to) = found else {
        return BuilderAction::Disconnected { from, output };
    };
    BuilderAction::Connected { from, output, to }
}

/// Connecting without dragging: every way out of the step, with the steps it may lead to.
#[component]
fn StepMenu(
    step: Step,
    graph: Graph,
    lines: Vec<OutputLine>,
    on_action: EventHandler<BuilderAction>,
    on_remove: EventHandler<&'static str>,
) -> Element {
    let id = step.id;
    let targets = targets_of(&graph, id);
    let target_ids = targets.iter().map(|target| target.id);
    let target_ids: Vec<&'static str> = target_ids.collect();
    let name = shown_name_of(&step);
    let trigger_label = format!("Actions for {name}");
    let look = button_variants(ButtonVariant::Ghost, ButtonSize::IconSm);
    let trigger_class = cn(&[&look, MENU_TRIGGER]);
    let groups = lines.iter().map(|line| {
        let output = line.output;
        let output_key = output.key();
        let ids = target_ids.clone();
        let label = connect_label_of(line);
        let picked = picked_of(line);
        let items = targets.iter().map(|target| {
            let target_name = shown_name_of(target);
            rsx! {
                DropdownMenuRadioItem { key: "{target.id}", value: target.id, "{target_name}" }
            }
        });
        // `aria-label` of the group: the Dioxus radio group takes no attribute of its own.
        rsx! {
            div { key: "{output_key}",
                DropdownMenuLabel { "{label}" }
                DropdownMenuRadioGroup {
                    value: picked,
                    on_value_change: move |next: String| {
                        let action = connect_action_of(id, output, &ids, &next);
                        on_action.call(action);
                    },
                    {items}
                    DropdownMenuRadioItem { value: NOTHING, "Nothing" }
                }
            }
        }
    });
    rsx! {
        DropdownMenu {
            DropdownMenuTrigger {
                class: trigger_class,
                "data-canvas-control": "true",
                "data-step-menu": id,
                aria_label: trigger_label,
                EllipsisIcon {}
            }
            DropdownMenuContent { align: Align::End, class: "min-w-52",
                {groups}
                DropdownMenuSeparator {}
                DropdownMenuItem {
                    variant: DropdownMenuItemVariant::Destructive,
                    onclick: move |_| on_remove.call(id),
                    TrashIcon {}
                    "Delete step"
                }
            }
        }
    }
}

/// One step on the canvas: its card, its menu and its ports. `problems` are the problems of this
/// step alone; `is_open` says the inspector shows it; `is_lifted` says a pointer moves it along the
/// grid; `held_output` is the output a wire is held out of, by a pointer or by the demonstration.
/// A press on the card opens it through the script of the canvas, which knows a press from a move;
/// `on_reveal` hears that the card took the focus, `on_keys` the keys pressed on it.
#[component]
pub fn StepCard(
    step: Step,
    place: StepPlace,
    graph: Graph,
    problems: Vec<Problem>,
    aim: Aim,
    is_selected: bool,
    is_open: bool,
    is_lifted: bool,
    held_output: Option<OutputId>,
    inspector_id: String,
    on_reveal: EventHandler<()>,
    on_keys: EventHandler<KeyboardEvent>,
    on_action: EventHandler<BuilderAction>,
    on_remove: EventHandler<&'static str>,
) -> Element {
    let id = step.id;
    let lines = output_lines_of(&graph, &step);
    let is_reached = graph.connections.iter().any(|link| link.to == id);
    let is_resting_selected = is_selected && aim == Aim::Idle;
    let card_style = card_style_of(&place);
    let place_class = cn(&[PLACE, lifted_layer_of(is_lifted)]);
    let button_class = cn(&[
        CARD,
        resting_ring_of(is_resting_selected),
        lifted_look_of(is_lifted),
        aim_class_of(aim),
    ]);
    let label = spoken_of(&step, &lines, &problems);
    let kind = kind_word_of(step.kind);
    let name = shown_name_of(&step).to_string();
    let first_problem = problems.first().map(|problem| problem.line.clone());
    let detail = detail_of(&step);
    let input_port = place.input.map(|input| {
        let style = port_style_of(input, &place);
        let dot = cn(&[DOT, input_dot_of(aim, is_reached)]);
        (style, dot)
    });
    let output_ports = lines.iter().filter_map(|line| {
        let port = place.output_of(line.output)?;
        let style = port_style_of(port, &place);
        let is_held = held_output == Some(line.output);
        let is_wired = line.target.is_some();
        let dot = cn(&[DOT, DOT_HOVER, output_dot_of(is_held, is_wired)]);
        let key = line.output.key();
        let mark = rsx! {
            span {
                key: "{key}",
                "data-port": key,
                "aria-hidden": "true",
                style: "{style}",
                class: cn(&[PORT, "cursor-crosshair"]),
                span { class: dot }
            }
        };
        Some(mark)
    });
    rsx! {
        div { "data-step": id, style: "{card_style}", class: place_class,
            button {
                r#type: "button",
                "data-step-button": id,
                aria_label: label,
                aria_expanded: "{is_open}",
                aria_controls: inspector_id,
                onfocus: move |_| on_reveal.call(()),
                onkeydown: move |event: KeyboardEvent| on_keys.call(event),
                class: button_class,
                StepTile { step: step.clone() }
                span { class: "flex max-h-full min-w-0 flex-1 flex-col overflow-hidden",
                    span { class: "text-muted-foreground pe-6 text-[11px] leading-4",
                        "{kind}"
                    }
                    span { class: "line-clamp-2 text-[13px] leading-5 font-medium break-words",
                        "{name}"
                    }
                    if let Some(line) = first_problem {
                        span { class: "text-warning-foreground flex items-start gap-1 text-xs leading-4",
                            TriangleAlertIcon { class: "mt-0.5 size-3 shrink-0" }
                            span { class: "line-clamp-2", "{line}" }
                        }
                    } else {
                        span { class: "text-muted-foreground line-clamp-2 text-xs leading-4",
                            "{detail}"
                        }
                    }
                }
            }
            StepMenu {
                step: step.clone(),
                graph: graph.clone(),
                lines: lines.clone(),
                on_action,
                on_remove,
            }
            if let Some((style, dot)) = input_port {
                span {
                    "aria-hidden": "true",
                    style: "{style}",
                    class: cn(&[PORT, "pointer-events-none"]),
                    span { class: dot }
                }
            }
            {output_ports}
        }
    }
}
