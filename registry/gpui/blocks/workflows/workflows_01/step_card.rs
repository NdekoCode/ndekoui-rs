use gpui::KeyDownEvent;
use ndekoui_gpui::control::stop_propagation;
use ndekoui_gpui::html;
use ndekoui_gpui::icons::{EllipsisIcon, TrashIcon, TriangleAlertIcon};
use ndekoui_gpui::position::Align;
use ndekoui_gpui::prelude::*;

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

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Aim {
    Idle,
    Source,
    Open,
    Aimed,
    Closed,
}

fn card_look() -> Look {
    Look::new()
        .bg(theme().card)
        .ring(theme().hairline, theme().border)
        .flex()
        .size_full()
        .cursor_pointer()
        .items_center()
        .gap_2p5()
        .rounded(theme().radius_xl)
        .p_2p5()
        .text_left()
        .shadow_css(&[BoxShadow::new(px(0.0), px(1.0), black().opacity(0.04)).blur_radius(px(2.0))])
        .transition(Moves::SHADOW | Moves::OPACITY, 150, Curve::Default)
        .hover(|look| look.ring_color(theme().foreground.opacity(0.25)))
        .focus_visible(|look| {
            look.ring(px(2.0), theme().ring)
                .ring_offset(px(2.0), theme().background)
        })
}

fn place_look() -> Look {
    Look::new()
        .absolute()
        .top_0()
        .left_0()
        .transition(Moves::MOVE, 150, Curve::OutStrong)
}

fn port_look() -> Look {
    Look::new()
        .group("port")
        .absolute()
        .top_0()
        .left_0()
        .flex()
        .size_6()
        .items_center()
        .justify_center()
}

fn dot_look() -> Look {
    Look::new()
        .ring_width(theme().hairline)
        .size_2p5()
        .rounded_full()
        .transition(
            Moves::MOVE | Moves::COLORS | Moves::SHADOW,
            150,
            Curve::OutStrong,
        )
}

fn dot_hover_look() -> Look {
    Look::new().group_hover("port", |look| look.ring_color(theme().primary).scale(1.25))
}

fn dot_free_look() -> Look {
    Look::new()
        .bg(theme().card)
        .ring_color(theme().foreground.opacity(0.3))
}

fn dot_wired_look() -> Look {
    Look::new()
        .bg(theme().foreground.opacity(0.45))
        .ring_color(transparent_black())
}

fn dot_open_look() -> Look {
    Look::new()
        .bg(theme().card)
        .ring(px(2.0), theme().primary)
        .scale(1.25)
}

fn dot_held_look() -> Look {
    Look::new()
        .bg(theme().primary)
        .ring_color(theme().primary)
        .scale(1.5)
}

const NOTHING: &str = "nothing";

fn menu_trigger_look() -> Look {
    Look::new().text_color(theme().muted_foreground).size_6()
}

fn aim_look_of(aim: Aim) -> Look {
    match aim {
        Aim::Idle => Look::new(),
        Aim::Source => Look::new(),
        Aim::Open => Look::new().ring(px(2.0), theme().primary.opacity(0.45)),
        Aim::Aimed => Look::new().ring(px(2.0), theme().primary),
        Aim::Closed => Look::new().opacity(0.45),
    }
}

fn resting_ring_of(is_resting_selected: bool) -> Look {
    if is_resting_selected {
        return Look::new().ring(px(2.0), theme().primary.opacity(0.6));
    }
    Look::new()
}

fn lifted_look_of(is_lifted: bool) -> Look {
    if is_lifted {
        return Look::new().cursor_grabbing().shadow_css(&[
            BoxShadow::new(px(0.0), px(10.0), black().opacity(0.1))
                .blur_radius(px(15.0))
                .spread_radius(px(-3.0)),
            BoxShadow::new(px(0.0), px(4.0), black().opacity(0.1))
                .blur_radius(px(6.0))
                .spread_radius(px(-4.0)),
        ]);
    }
    Look::new()
}

fn lifted_layer_of(is_lifted: bool) -> Look {
    if is_lifted {
        return Look::new().z(10);
    }
    Look::new()
}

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

fn input_dot_of(aim: Aim, is_reached: bool) -> Look {
    if aim == Aim::Aimed {
        return dot_held_look();
    }
    if aim == Aim::Open {
        return dot_open_look();
    }
    if is_reached {
        return dot_wired_look();
    }
    dot_free_look()
}

fn output_dot_of(is_held: bool, is_wired: bool) -> Look {
    if is_held {
        return dot_held_look();
    }
    if is_wired {
        return dot_wired_look();
    }
    dot_free_look()
}

fn port_style_of(port: Point, place: &StepPlace) -> Look {
    let x = port.x - place.rect.x - 12.0;
    let y = port.y - place.rect.y - 12.0;
    Look::new().translate(px(x as f32), px(y as f32))
}

fn card_style_of(place: &StepPlace) -> Look {
    let rect = place.rect;
    Look::new()
        .w(px(rect.width as f32))
        .h(px(rect.height as f32))
        .translate(px(rect.x as f32), px(rect.y as f32))
}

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

struct StepMenu {
    key: Key,
    step: Step,
    graph: Graph,
    lines: Vec<OutputLine>,
    on_action: EventHandler<BuilderAction>,
    on_remove: EventHandler<&'static str>,
}

component!(StepMenu);

impl StepMenu {
    #[track_caller]
    pub fn new(step: Step, graph: Graph, lines: Vec<OutputLine>) -> Self {
        Self {
            key: Key::here(),
            step,
            graph,
            lines,
            on_action: Callback::new(|_| {}),
            on_remove: Callback::new(|_| {}),
        }
    }

    pub fn on_action(mut self, on_action: impl Fn(BuilderAction) + 'static) -> Self {
        self.on_action = Callback::new(on_action);
        self
    }

    pub fn on_remove(mut self, on_remove: impl Fn(&'static str) + 'static) -> Self {
        self.on_remove = Callback::new(on_remove);
        self
    }
}

impl RenderOnce for StepMenu {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self {
            step,
            graph,
            lines,
            on_action,
            on_remove,
            ..
        } = self;

        let id = step.id;
        let targets = targets_of(&graph, id);
        let target_ids = targets.iter().map(|target| target.id);
        let target_ids: Vec<&'static str> = target_ids.collect();
        let name = shown_name_of(&step);
        let trigger_label = format!("Actions for {name}");
        let look = button_variants(ButtonVariant::Ghost, ButtonSize::IconSm);
        let trigger_look = cn([look, menu_trigger_look()]);
        let groups = lines.iter().map(|line| {
            let output = line.output;
            let output_key = output.key();
            let ids = target_ids.clone();
            let label = connect_label_of(line);
            let picked = picked_of(line);
            let items = targets.iter().map(|target| {
                let target_name = shown_name_of(target);
                DropdownMenuRadioItem::new()
                    .key(target.id)
                    .value(target.id)
                    .child(target_name.to_string())
                    .into_any_element()
            });
            div()
                .id(output_key)
                .child(DropdownMenuLabel::new().child(label))
                .child(
                    DropdownMenuRadioGroup::new()
                        .value(picked)
                        .on_value_change({
                            let on_action = on_action.clone();
                            move |next: String| {
                                let action = connect_action_of(id, output, &ids, &next);
                                on_action.call(action);
                            }
                        })
                        .children(items)
                        .child(DropdownMenuRadioItem::new().value(NOTHING).child("Nothing")),
                )
                .into_any_element()
        });
        DropdownMenu::new()
            .child(
                DropdownMenuTrigger::new()
                    .look(trigger_look)
                    .aria_label(trigger_label)
                    .child(EllipsisIcon::new()),
            )
            .child(
                DropdownMenuContent::new()
                    .look(Look::new().min_w(rems(13.0)))
                    .align(Align::End)
                    .children(groups)
                    .child(DropdownMenuSeparator::new())
                    .child(
                        DropdownMenuItem::new()
                            .variant(DropdownMenuItemVariant::Destructive)
                            .on_click(move |_| on_remove.call(id))
                            .child(TrashIcon::new())
                            .child("Delete step"),
                    ),
            )
    }
}

pub struct StepCard {
    key: Key,
    step: Step,
    place: StepPlace,
    graph: Graph,
    problems: Vec<Problem>,
    aim: Aim,
    is_selected: bool,
    is_open: bool,
    is_lifted: bool,
    held_output: Option<OutputId>,
    on_open: EventHandler<bool>,
    on_reveal: EventHandler<()>,
    on_keys: EventHandler<KeyDownEvent>,
    on_action: EventHandler<BuilderAction>,
    on_remove: EventHandler<&'static str>,
}

component!(StepCard);

#[allow(dead_code)]
impl StepCard {
    #[track_caller]
    pub fn new(
        step: Step,
        place: StepPlace,
        graph: Graph,
        problems: Vec<Problem>,
        aim: Aim,
    ) -> Self {
        Self {
            key: Key::here(),
            step,
            place,
            graph,
            problems,
            aim,
            is_selected: false,
            is_open: false,
            is_lifted: false,
            held_output: None,
            on_open: Callback::new(|_| {}),
            on_reveal: Callback::new(|_| {}),
            on_keys: Callback::new(|_| {}),
            on_action: Callback::new(|_| {}),
            on_remove: Callback::new(|_| {}),
        }
    }

    pub fn is_selected(mut self, is_selected: bool) -> Self {
        self.is_selected = is_selected;
        self
    }

    pub fn is_open(mut self, is_open: bool) -> Self {
        self.is_open = is_open;
        self
    }

    pub fn is_lifted(mut self, is_lifted: bool) -> Self {
        self.is_lifted = is_lifted;
        self
    }

    pub fn held_output(mut self, held_output: OutputId) -> Self {
        self.held_output = Some(held_output);
        self
    }

    /// Told whether the step was opened from the keyboard.
    pub fn on_open(mut self, on_open: impl Fn(bool) + 'static) -> Self {
        self.on_open = Callback::new(on_open);
        self
    }

    pub fn on_reveal(mut self, on_reveal: impl Fn(()) + 'static) -> Self {
        self.on_reveal = Callback::new(on_reveal);
        self
    }

    pub fn on_keys(mut self, on_keys: impl Fn(KeyDownEvent) + 'static) -> Self {
        self.on_keys = Callback::new(on_keys);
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
}

impl RenderOnce for StepCard {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self {
            step,
            place,
            graph,
            problems,
            aim,
            is_selected,
            is_open,
            is_lifted,
            held_output,
            on_open,
            on_reveal,
            on_keys,
            on_action,
            on_remove,
            ..
        } = self;

        let id = step.id;
        let lines = output_lines_of(&graph, &step);
        let is_reached = graph.connections.iter().any(|link| link.to == id);
        let is_resting_selected = is_selected && aim == Aim::Idle;
        let card_style = card_style_of(&place);
        let own_place_look = cn([place_look(), lifted_layer_of(is_lifted)]);
        let button_look = cn([
            card_look(),
            resting_ring_of(is_resting_selected),
            lifted_look_of(is_lifted),
            aim_look_of(aim),
        ]);
        let label = spoken_of(&step, &lines, &problems);
        let kind = kind_word_of(step.kind);
        let name = shown_name_of(&step).to_string();
        let first_problem = problems.first().map(|problem| problem.line.clone());
        let detail = detail_of(&step);
        let input_port = place.input.map(|input| {
            let style = port_style_of(input, &place);
            let dot = cn([dot_look(), input_dot_of(aim, is_reached)]);
            (style, dot)
        });
        let output_ports = lines.iter().filter_map(|line| {
            let port = place.output_of(line.output)?;
            let style = port_style_of(port, &place);
            let is_held = held_output == Some(line.output);
            let is_wired = line.target.is_some();
            let dot = cn([
                dot_look(),
                dot_hover_look(),
                output_dot_of(is_held, is_wired),
            ]);
            let key = line.output.key();
            let mark = div()
                .id(key)
                .look(cn([port_look(), Look::new().cursor_crosshair(), style]))
                .child(div().look(dot))
                .into_any_element();
            Some(mark)
        });
        div()
            .look(cn([own_place_look, card_style]))
            .child(
                html::button()
                    .look(button_look)
                    .data(format!("step-button={id}"), true)
                    .aria_label(label)
                    .aria_expanded(is_open)
                    .on_click(move |event| on_open.call(event.is_keyboard()))
                    .on_focus(move |_| on_reveal.call(()))
                    .on_key_down(move |event: KeyDownEvent| on_keys.call(event))
                    .child(StepTile::new(step.clone()))
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .flex()
                                    .max_h_full()
                                    .min_w_0()
                                    .flex_1()
                                    .flex_col()
                                    .overflow_hidden(),
                            )
                            .child(
                                div()
                                    .look(
                                        Look::new()
                                            .text_color(theme().muted_foreground)
                                            .pr_6()
                                            .text_size(px(11.0))
                                            .line_height(rems(1.0)),
                                    )
                                    .child(kind),
                            )
                            .child(
                                div()
                                    .look(
                                        Look::new()
                                            .line_clamp(2)
                                            .text_size(px(13.0))
                                            .line_height(rems(1.25))
                                            .font_weight(FontWeight::MEDIUM),
                                    )
                                    .child(name),
                            )
                            .map(|parent| {
                                if let Some(line) = first_problem {
                                    return parent.child(
                                        div()
                                            .look(
                                                Look::new()
                                                    .text_color(theme().warning_foreground)
                                                    .flex()
                                                    .items_start()
                                                    .gap_1()
                                                    .text_xs()
                                                    .line_height(rems(1.0)),
                                            )
                                            .child(TriangleAlertIcon::new().look(
                                                Look::new().mt_0p5().size_3().flex_shrink_0(),
                                            ))
                                            .child(
                                                div().look(Look::new().line_clamp(2)).child(line),
                                            ),
                                    );
                                }
                                parent.child(
                                    div()
                                        .look(
                                            Look::new()
                                                .text_color(theme().muted_foreground)
                                                .line_clamp(2)
                                                .text_xs()
                                                .line_height(rems(1.0)),
                                        )
                                        .child(detail),
                                )
                            }),
                    ),
            )
            .child(
                html::tag()
                    .look(Look::new().absolute().top_1().right_1())
                    .on_pointer_down(|_| stop_propagation())
                    .child(
                        StepMenu::new(step.clone(), graph.clone(), lines.clone())
                            .on_action(move |event| on_action.call(event))
                            .on_remove(move |event| on_remove.call(event)),
                    ),
            )
            .when_some(input_port, |parent, (style, dot)| {
                parent.child(
                    div()
                        .look(cn([port_look(), Look::new().pointer_events_none(), style]))
                        .child(div().look(dot)),
                )
            })
            .children(output_ports)
    }
}
