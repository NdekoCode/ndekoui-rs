use leptos::ev;
use leptos::prelude::*;
use ndekoui_leptos::cn;
use ndekoui_leptos::icons::{EllipsisIcon, TrashIcon, TriangleAlertIcon};
use ndekoui_leptos::position::Align;

use crate::components::ui::button::{ButtonSize, ButtonVariant, button_variants};
use crate::components::ui::dropdown_menu::{
    DropdownMenu, DropdownMenuContent, DropdownMenuItem, DropdownMenuItemVariant,
    DropdownMenuLabel, DropdownMenuRadioGroup, DropdownMenuRadioItem, DropdownMenuSeparator,
    DropdownMenuTrigger,
};

use super::data::{
    OutputId, Step, choice_of, fields_of, kind_word_of, output_word_of, shown_name_of,
};
use super::graph::{Graph, OutputLine, Problem, output_lines_of, step_of, targets_of};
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

const PORT: &str = "group/port absolute top-0 left-0 flex size-6 items-center justify-center";

const DOT: &str = "hairline-ring size-2.5 rounded-full transition-[scale,background-color,box-shadow] duration-150 ease-(--ease-out-strong)";

const DOT_FREE: &str = "bg-card ring-foreground/30";

const DOT_WIRED: &str = "bg-foreground/45 ring-transparent";

const DOT_OPEN: &str = "bg-card ring-primary scale-125 ring-2";

const DOT_HELD: &str = "bg-primary ring-primary scale-150";

const OUTPUT_HOVER: &str = "group-hover/port:ring-primary group-hover/port:scale-125";

const WRAPPER: &str =
    "absolute top-0 left-0 transition-transform duration-150 ease-(--ease-out-strong)";

const NOTHING: &str = "nothing";

fn aim_class_of(aim: Aim) -> &'static str {
    match aim {
        Aim::Idle => "",
        Aim::Source => "",
        Aim::Open => "ring-primary/45 ring-2",
        Aim::Aimed => "ring-primary ring-2",
        Aim::Closed => "opacity-45",
    }
}

fn resting_selected_of(is_resting_selected: bool) -> &'static str {
    if is_resting_selected {
        return "ring-primary/60 ring-2";
    }
    ""
}

fn lifted_ring_of(is_lifted: bool) -> &'static str {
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
    let mut parts = Vec::new();
    for spec in fields_of(step.kind) {
        let value = step.value_of(spec.id);
        let choice = choice_of(&spec.look, value);
        let label = choice.map_or(value, |choice| choice.label);
        if !label.is_empty() {
            parts.push(label.to_string());
        }
    }
    parts.join(" · ")
}

fn lead_word_of(line: &OutputLine) -> String {
    if let Some(target) = &line.target {
        return format!("{} leads to {}", line.word, shown_name_of(target));
    }
    if line.output == OutputId::Next {
        return "The flow ends here".to_string();
    }
    format!("{} leads nowhere", line.word)
}

fn problems_word_of(problems: &[Problem]) -> String {
    let lines: Vec<&str> = problems
        .iter()
        .map(|problem| problem.line.as_str())
        .collect();
    let Some(first) = lines.first() else {
        return String::new();
    };
    if lines.len() == 1 {
        return format!("1 problem: {first}.");
    }
    format!("{} problems: {}.", lines.len(), lines.join(", "))
}

/// The step said in full, since its place and its wires are only drawn.
fn spoken_of(step: &Step, lines: &[OutputLine], problems: &[Problem]) -> String {
    let leads: Vec<String> = lines.iter().map(lead_word_of).collect();
    let kind = kind_word_of(step.kind);
    let name = format!("{kind}: {}.", shown_name_of(step));
    let problems_word = problems_word_of(problems);
    format!("{name} {}. {problems_word}", leads.join(". "))
}

fn connect_label_of(output: OutputId) -> String {
    if output == OutputId::Next {
        return "Connect to".to_string();
    }
    let word = output_word_of(output).to_lowercase();
    format!("If {word}, connect to")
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

fn line_of(lines: &[OutputLine], output: OutputId) -> Option<OutputLine> {
    let found = lines.iter().find(|line| line.output == output)?;
    Some(found.clone())
}

fn picked_of(line: Option<OutputLine>) -> String {
    let target = line.and_then(|line| line.target);
    let Some(target) = target else {
        return NOTHING.to_string();
    };
    target.id.to_string()
}

fn ids_of(steps: &[Step]) -> Vec<&'static str> {
    let ids = steps.iter().map(|step| step.id);
    ids.collect()
}

fn target_id_of(targets: &[Step], next: &str) -> Option<&'static str> {
    let target = step_of(targets, Some(next))?;
    Some(target.id)
}

fn outputs_in(lines: &[OutputLine]) -> Vec<OutputId> {
    let outputs = lines.iter().map(|line| line.output);
    outputs.collect()
}

fn first_line_of(problems: &[Problem]) -> Option<String> {
    let first = problems.first()?;
    Some(first.line.clone())
}

fn target_name_of(targets: &[Step], id: &'static str) -> String {
    let Some(target) = step_of(targets, Some(id)) else {
        return String::new();
    };
    shown_name_of(target).to_string()
}

/// One way out of the step in its menu: the steps it may lead to, or nothing.
#[component]
fn MenuSection(
    output: OutputId,
    step_id: &'static str,
    lines: Memo<Vec<OutputLine>>,
    targets: Memo<Vec<Step>>,
    on_action: Callback<BuilderAction>,
) -> impl IntoView {
    let line = Memo::new(move |_| lines.with(|lines| line_of(lines, output)));
    let picked = Signal::derive(move || picked_of(line.get()));
    let target_ids = move || targets.with(|targets| ids_of(targets));
    let connect = move |next: String| {
        let found = targets.with_untracked(|targets| target_id_of(targets, &next));
        if let Some(to) = found {
            on_action.run(BuilderAction::Connected {
                from: step_id,
                output,
                to,
            });
            return;
        }
        on_action.run(BuilderAction::Disconnected {
            from: step_id,
            output,
        });
    };
    let label = connect_label_of(output);
    let group_label = label.clone();
    view! {
        <div>
            <DropdownMenuLabel>{label}</DropdownMenuLabel>
            <DropdownMenuRadioGroup attr:aria-label=group_label value=picked on_value_change=connect>
                <For each=target_ids key=|id| *id let:target_id>
                    <DropdownMenuRadioItem value=target_id>
                        {move || targets.with(|targets| target_name_of(targets, target_id))}
                    </DropdownMenuRadioItem>
                </For>
                <DropdownMenuRadioItem value=NOTHING>"Nothing"</DropdownMenuRadioItem>
            </DropdownMenuRadioGroup>
        </div>
    }
}

/// Connecting without dragging: every way out of the step, with the steps it may lead to.
#[component]
fn StepMenu(
    step: Signal<Step>,
    graph: Signal<Graph>,
    lines: Memo<Vec<OutputLine>>,
    on_action: Callback<BuilderAction>,
    on_remove: Callback<&'static str>,
) -> impl IntoView {
    let id = step.with_untracked(|step| step.id);
    let targets = Memo::new(move |_| graph.with(|graph| targets_of(graph, id)));
    let outputs = move || lines.with(|lines| outputs_in(lines));
    let trigger_label = move || {
        let name = step.with(|step| shown_name_of(step).to_string());
        format!("Actions for {name}")
    };
    let button_look = button_variants(ButtonVariant::Ghost, ButtonSize::IconSm);
    let trigger_class = cn(&[
        &button_look,
        "text-muted-foreground absolute top-1 right-1 size-6",
    ]);
    view! {
        <DropdownMenu>
            <DropdownMenuTrigger
                attr:data-canvas-control="true"
                attr:data-step-menu=id
                attr:aria-label=trigger_label
                class=trigger_class
            >
                <EllipsisIcon />
            </DropdownMenuTrigger>
            <DropdownMenuContent align=Align::End class="min-w-52">
                <For each=outputs key=|output| output.key() let:output>
                    <MenuSection
                        output=output
                        step_id=id
                        lines=lines
                        targets=targets
                        on_action=on_action
                    />
                </For>
                <DropdownMenuSeparator />
                <DropdownMenuItem
                    variant=DropdownMenuItemVariant::Destructive
                    on_click=move |_| on_remove.run(id)
                >
                    <TrashIcon />
                    "Delete step"
                </DropdownMenuItem>
            </DropdownMenuContent>
        </DropdownMenu>
    }
}

/// One step of the flow on the canvas: its card, which opens it in the inspector, its menu and
/// its ports. `is_open` says the inspector shows it, `is_lifted` that a pointer is moving it along
/// the grid, and `held_output` the output a wire is held out of, by a pointer or by the
/// demonstration.
#[component]
pub fn StepCard(
    #[prop(into)] step: Signal<Step>,
    #[prop(into)] place: Signal<StepPlace>,
    graph: Signal<Graph>,
    /// The problems of this step alone.
    #[prop(into)]
    problems: Signal<Vec<Problem>>,
    #[prop(into)] aim: Signal<Aim>,
    #[prop(into)] is_selected: Signal<bool>,
    #[prop(into)] is_open: Signal<bool>,
    #[prop(into)] is_lifted: Signal<bool>,
    #[prop(into)] held_output: Signal<Option<OutputId>>,
    inspector_id: String,
    on_open: Callback<(&'static str, bool)>,
    on_reveal: Callback<&'static str>,
    on_action: Callback<BuilderAction>,
    on_remove: Callback<&'static str>,
) -> impl IntoView {
    let id = step.with_untracked(|step| step.id);
    let lines = Memo::new(move |_| {
        let current = step.get();
        graph.with(|graph| output_lines_of(graph, &current))
    });
    let first_problem = Memo::new(move |_| problems.with(|problems| first_line_of(problems)));
    let is_reached =
        Memo::new(move |_| graph.with(|graph| graph.connections.iter().any(|link| link.to == id)));
    let label = move || {
        let current = step.get();
        let current_lines = lines.get();
        problems.with(|problems| spoken_of(&current, &current_lines, problems))
    };
    let expanded = move || is_open.get().to_string();
    let card_style = move || place.with(card_style_of);
    let wrapper_class = move || {
        let layer = lifted_layer_of(is_lifted.get());
        cn(&[WRAPPER, layer])
    };
    let button_class = move || {
        let current_aim = aim.get();
        let is_resting = current_aim == Aim::Idle;
        let is_resting_selected = is_selected.get() && is_resting;
        let resting = resting_selected_of(is_resting_selected);
        let lifted = lifted_ring_of(is_lifted.get());
        let aimed = aim_class_of(current_aim);
        cn(&[CARD, resting, lifted, aimed])
    };
    let open = move |event: ev::MouseEvent| {
        let is_from_keyboard = event.detail() == 0;
        on_open.run((id, is_from_keyboard));
    };
    let kind_word = move || step.with(|step| kind_word_of(step.kind));
    let name = move || step.with(|step| shown_name_of(step).to_string());
    let detail = move || step.with(detail_of);
    let note = move || {
        let Some(line) = first_problem.get() else {
            return view! {
                <span class="text-muted-foreground line-clamp-2 text-xs leading-4">{detail}</span>
            }
            .into_any();
        };
        view! {
            <span class="text-warning-foreground flex items-start gap-1 text-xs leading-4">
                <TriangleAlertIcon class="mt-0.5 size-3 shrink-0" />
                <span class="line-clamp-2">{line}</span>
            </span>
        }
        .into_any()
    };
    let input_port = move || {
        let current = place.get();
        let input = current.input?;
        let port_style = port_style_of(input, &current);
        let port_class = cn(&[PORT, "pointer-events-none"]);
        let dot_class = move || {
            let dot = input_dot_of(aim.get(), is_reached.get());
            cn(&[DOT, dot])
        };
        let port = view! {
            <span aria-hidden="true" style=port_style class=port_class>
                <span class=dot_class></span>
            </span>
        };
        Some(port)
    };
    let output_ports = move || {
        let current = place.get();
        let held = held_output.get();
        let current_lines = lines.get();
        let ports = current_lines.into_iter().filter_map(|line| {
            let port = current.output_of(line.output)?;
            let is_held = held == Some(line.output);
            let is_wired = line.target.is_some();
            let dot = output_dot_of(is_held, is_wired);
            let dot_class = cn(&[DOT, OUTPUT_HOVER, dot]);
            let port_style = port_style_of(port, &current);
            let port_class = cn(&[PORT, "cursor-crosshair"]);
            let port_view = view! {
                <span
                    data-port=line.output.key()
                    aria-hidden="true"
                    style=port_style
                    class=port_class
                >
                    <span class=dot_class></span>
                </span>
            };
            Some(port_view)
        });
        ports.collect_view()
    };
    view! {
        <div data-step=id style=card_style class=wrapper_class>
            <button
                type="button"
                data-step-button=id
                aria-label=label
                aria-expanded=expanded
                aria-controls=inspector_id
                on:click=open
                on:focus=move |_| on_reveal.run(id)
                class=button_class
            >
                <StepTile step=step />
                <span class="flex max-h-full min-w-0 flex-1 flex-col overflow-hidden">
                    <span class="text-muted-foreground pe-6 text-[11px] leading-4">{kind_word}</span>
                    <span class="line-clamp-2 text-[13px] leading-5 font-medium break-words">
                        {name}
                    </span>
                    {note}
                </span>
            </button>
            <StepMenu
                step=step
                graph=graph
                lines=lines
                on_action=on_action
                on_remove=on_remove
            />
            {input_port}
            {output_ports}
        </div>
    }
}
