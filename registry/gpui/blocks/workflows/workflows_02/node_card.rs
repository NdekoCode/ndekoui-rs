use gpui::{ClickEvent, Empty, Role};
use ndekoui_gpui::control::stop_propagation;
use ndekoui_gpui::drawing::{RenderRoots, Roots, roots};
use ndekoui_gpui::icons::{
    ArrowRightIcon, CircleCheckIcon, CircleXIcon, CpuIcon, FileTextIcon, MessageSquareTextIcon,
    MinusIcon, PlusIcon, ScissorsIcon, SearchIcon,
};
use ndekoui_gpui::prelude::*;
use ndekoui_gpui::{html, paint};

use crate::components::core::motion_number::MotionNumber;
use crate::components::lib::demonstration::pressed_quiet_of;
use crate::components::lib::recipes::ControlSize;
use crate::components::ui::badge::{Badge, BadgeVariant};
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::components::ui::chat_motion::Swap;
use crate::components::ui::dropdown_menu::{
    DropdownMenu, DropdownMenuContent, DropdownMenuLabel, DropdownMenuRadioGroup,
    DropdownMenuRadioItem, DropdownMenuShortcut, DropdownMenuTrigger,
};
use crate::components::ui::input::Input;
use crate::components::ui::select::{
    ItemLabel, Select, SelectContent, SelectItem, SelectTrigger, SelectValue,
};
use crate::components::ui::slider::Slider;

use super::data::{
    CHUNK_SIZE, EMBED_MODELS, NODES, NodeId, Params, PortType, TOP_K, node_of, type_word_of,
};
use super::layout::{NodePlace, Point};
use super::pipeline::refusal_of;
use super::session::{GraphAction, NodeRun, ParamsChange, RunStatus, Wire};
use super::wires::type_color_of;

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Aim {
    Idle,
    Source,
    Open,
    Aimed,
    Refusing,
    Closed,
}

fn card_look() -> Look {
    Look::new()
        .bg(theme().card)
        .ring(theme().hairline, theme().border)
        .flex()
        .size_full()
        .flex_col()
        .rounded(theme().radius_xl)
        .p_2p5()
        .shadow_css(&[BoxShadow::new(px(0.0), px(1.0), black().opacity(0.04)).blur_radius(px(2.0))])
        .transition(Moves::SHADOW | Moves::OPACITY, 150, Curve::Default)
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
        .rounded_full()
}

fn dot_look() -> Look {
    Look::new()
        .ring(px(2.0), theme().card)
        .size_3()
        .rounded_full()
        .transition(Moves::MOVE, 150, Curve::OutStrong)
        .group_hover("port", |look| look.scale(1.25))
        .group_focus_visible("port", |look| look.scale(1.25))
}

const NOTHING: &str = "nothing";

fn ring_look() -> Look {
    Look::new()
        .stroke(theme().primary)
        .fill_none()
        .stroke_width(px(2.0))
        .transition(Moves::SIZE, 150, Curve::Linear)
        .stroke_offset(0.0)
        .starting(|look| look.stroke_offset(1.0))
}

fn glyph_of(id: NodeId) -> AnyElement {
    match id {
        NodeId::Load => FileTextIcon::new()
            .look(Look::new().size_3p5())
            .into_any_element(),
        NodeId::Split => ScissorsIcon::new()
            .look(Look::new().size_3p5())
            .into_any_element(),
        NodeId::Embed => CpuIcon::new()
            .look(Look::new().size_3p5())
            .into_any_element(),
        NodeId::Search => SearchIcon::new()
            .look(Look::new().size_3p5())
            .into_any_element(),
        NodeId::Answer => MessageSquareTextIcon::new()
            .look(Look::new().size_3p5())
            .into_any_element(),
    }
}

fn status_word_of(status: RunStatus) -> &'static str {
    match status {
        RunStatus::Idle => "Not run",
        RunStatus::Running => "Running",
        RunStatus::Done => "Done",
        RunStatus::Cached => "Served from cache",
        RunStatus::Failed => "Failed",
        RunStatus::Skipped => "Skipped",
    }
}

fn status_ring_of(status: RunStatus) -> Look {
    match status {
        RunStatus::Running => Look::new().ring(px(2.0), theme().primary.opacity(0.6)),
        RunStatus::Failed => Look::new().ring(px(2.0), theme().destructive.opacity(0.5)),
        _ => Look::new(),
    }
}

fn aim_ring_of(aim: Aim) -> Look {
    match aim {
        Aim::Idle => Look::new(),
        Aim::Source => Look::new(),
        Aim::Open => Look::new().ring(px(2.0), theme().primary.opacity(0.45)),
        Aim::Aimed => Look::new().ring(px(2.0), theme().primary),
        Aim::Refusing => Look::new().ring(px(2.0), theme().destructive.opacity(0.7)),
        Aim::Closed => Look::new().opacity(0.5),
    }
}

fn port_style_of(port: Point, place: &NodePlace) -> Look {
    let x = port.x - place.rect.x - 12.0;
    let y = port.y - place.rect.y - 12.0;
    Look::new().translate(px(x as f32), px(y as f32))
}

fn dot_style_of(port_type: PortType) -> Look {
    let color = type_color_of(port_type);
    Look::new().bg(color)
}

fn held_dot_of(is_held: bool) -> Look {
    if is_held {
        return Look::new().scale(1.5);
    }
    Look::new()
}

fn stale_tone_of(is_stale: bool) -> Look {
    if is_stale {
        return Look::new().opacity(0.5);
    }
    Look::new()
}

struct TypeMark {
    key: Key,
    port_type: PortType,
}

component!(TypeMark);

impl TypeMark {
    #[track_caller]
    pub fn new(port_type: PortType) -> Self {
        Self {
            key: Key::here(),
            port_type,
        }
    }
}

impl RenderOnce for TypeMark {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self { port_type, .. } = self;

        let dot_style = dot_style_of(port_type);
        div()
            .look(Look::new().flex().items_center().gap_1())
            .child(div().look(cn([dot_style, Look::new().size_1p5().rounded_full()])))
            .child(type_word_of(port_type))
    }
}

struct ProgressRing {
    key: Key,
    ms: u64,
}

component!(ProgressRing);

impl ProgressRing {
    #[track_caller]
    pub fn new() -> Self {
        Self {
            key: Key::here(),
            ms: 0,
        }
    }

    pub fn ms(mut self, ms: u64) -> Self {
        self.ms = ms;
        self
    }
}

impl RenderOnce for ProgressRing {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self { ms, .. } = self;

        let ring_style = Look::new().transition_duration(ms as u64);
        paint::vector(16.0, 16.0)
            .look(Look::new().size_4().rotate(-90.0))
            .shape(
                paint::circle(8.0, 8.0, 6.0).look(
                    Look::new()
                        .stroke(theme().foreground.opacity(0.15))
                        .fill_none()
                        .stroke_width(px(2.0)),
                ),
            )
            .shape(
                paint::circle(8.0, 8.0, 6.0)
                    .look(cn([
                        Look::new().stroke_dash(&[1.0]),
                        ring_style,
                        ring_look(),
                    ]))
                    .attribute("pathLength", "1"),
            )
    }
}

fn status_glyph_of(status: RunStatus, ms: u64) -> AnyElement {
    match status {
        RunStatus::Running => ProgressRing::new().ms(ms).into_any_element(),
        RunStatus::Done => CircleCheckIcon::new()
            .look(Look::new().text_color(theme().success_foreground).size_4())
            .into_any_element(),
        RunStatus::Cached => Badge::new()
            .variant(BadgeVariant::Secondary)
            .child("Cached")
            .into_any_element(),
        RunStatus::Failed => CircleXIcon::new()
            .look(Look::new().text_color(theme().destructive_ink).size_4())
            .into_any_element(),
        RunStatus::Skipped => Badge::new()
            .variant(BadgeVariant::Outline)
            .child("Skipped")
            .into_any_element(),
        RunStatus::Idle => Empty.into_any_element(),
    }
}

struct StatusMark {
    key: Key,
    status: RunStatus,
    ms: u64,
}

component!(StatusMark);

impl StatusMark {
    #[track_caller]
    pub fn new(status: RunStatus) -> Self {
        Self {
            key: Key::here(),
            status,
            ms: 0,
        }
    }

    pub fn ms(mut self, ms: u64) -> Self {
        self.ms = ms;
        self
    }
}

impl RenderOnce for StatusMark {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self { status, ms, .. } = self;

        div()
            .look(Look::new().flex().h_5().flex_shrink_0().items_center())
            .child(Swap::new().swap_key(status.key().to_string()).content({
                let status = status.clone();
                move || status_glyph_of(status, ms)
            }))
            .child(
                div()
                    .look(Look::new().sr_only())
                    .child(status_word_of(status)),
            )
    }
}

struct SizeWidget {
    key: Key,
    title: &'static str,
    chunk_size: u32,
    is_locked: bool,
    on_action: EventHandler<GraphAction>,
}

roots!(SizeWidget);

impl SizeWidget {
    #[track_caller]
    pub fn new() -> Self {
        Self {
            key: Key::here(),
            title: "",
            chunk_size: 0,
            is_locked: false,
            on_action: Callback::new(|_| {}),
        }
    }

    pub fn title(mut self, title: &'static str) -> Self {
        self.title = title;
        self
    }

    pub fn chunk_size(mut self, chunk_size: u32) -> Self {
        self.chunk_size = chunk_size;
        self
    }

    pub fn is_locked(mut self, is_locked: bool) -> Self {
        self.is_locked = is_locked;
        self
    }

    pub fn on_action(mut self, on_action: impl Fn(GraphAction) + 'static) -> Self {
        self.on_action = Callback::new(on_action);
        self
    }
}

impl RenderRoots for SizeWidget {
    fn render_roots(self, _: &mut Window, _: &mut App) -> Roots {
        let Self {
            title,
            chunk_size,
            is_locked,
            on_action,
            ..
        } = self;

        let change = move |next: Vec<f64>| {
            let Some(first) = next.first() else {
                return;
            };
            let size = first.round() as u32;
            let change = ParamsChange::ChunkSize(size);
            on_action.call(GraphAction::ParamsChanged(change));
        };
        let thumb_label = format!("Chunk size of {title}, in tokens");
        Roots::new()
            .child(
                div()
                    .look(
                        Look::new()
                            .text_color(theme().muted_foreground)
                            .flex_shrink_0()
                            .text_xs()
                            .line_height(rems(1.0)),
                    )
                    .child("Size"),
            )
            .child(
                Slider::new()
                    .value(vec![f64::from(chunk_size)])
                    .min(f64::from(CHUNK_SIZE.min))
                    .max(f64::from(CHUNK_SIZE.max))
                    .step(f64::from(CHUNK_SIZE.step))
                    .disabled(is_locked)
                    .thumb_labels(vec![thumb_label])
                    .on_value_change(change),
            )
            .child(
                div()
                    .look(
                        Look::new()
                            .w_9()
                            .flex_shrink_0()
                            .text_right()
                            .text_xs()
                            .line_height(rems(1.0))
                            .tabular(),
                    )
                    .child(chunk_size.to_string()),
            )
    }
}

fn model_labels() -> Vec<ItemLabel> {
    let labels = EMBED_MODELS.iter().map(|model| {
        let value = model.value.value();
        ItemLabel::new(value.to_string(), model.label)
    });
    labels.collect()
}

struct ModelWidget {
    key: Key,
    title: &'static str,
    model: &'static str,
    is_locked: bool,
    on_action: EventHandler<GraphAction>,
}

component!(ModelWidget);

impl ModelWidget {
    #[track_caller]
    pub fn new() -> Self {
        Self {
            key: Key::here(),
            title: "",
            model: "",
            is_locked: false,
            on_action: Callback::new(|_| {}),
        }
    }

    pub fn title(mut self, title: &'static str) -> Self {
        self.title = title;
        self
    }

    pub fn model(mut self, model: &'static str) -> Self {
        self.model = model;
        self
    }

    pub fn is_locked(mut self, is_locked: bool) -> Self {
        self.is_locked = is_locked;
        self
    }

    pub fn on_action(mut self, on_action: impl Fn(GraphAction) + 'static) -> Self {
        self.on_action = Callback::new(on_action);
        self
    }
}

impl RenderOnce for ModelWidget {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self {
            title,
            model,
            is_locked,
            on_action,
            ..
        } = self;

        let picked = Some(model.to_string());
        let change = move |next: Option<String>| {
            let Some(next) = next else {
                return;
            };
            let found = EMBED_MODELS
                .iter()
                .find(|candidate| candidate.value.value() == next);
            let Some(chosen) = found else {
                return;
            };
            let change = ParamsChange::Model(chosen.value);
            on_action.call(GraphAction::ParamsChanged(change));
        };
        let trigger_label = format!("Model of {title}");
        let items = EMBED_MODELS.iter().map(|candidate| {
            let value = candidate.value.value();
            SelectItem::new()
                .key(value)
                .value(value)
                .child(candidate.label)
                .into_any_element()
        });
        Select::new()
            .items(model_labels())
            .value(picked)
            .disabled(is_locked)
            .on_value_change(change)
            .child(
                SelectTrigger::new()
                    .size(ControlSize::Sm)
                    .aria_label(trigger_label)
                    .child(SelectValue::new()),
            )
            .child(SelectContent::new().children(items))
    }
}

struct TopWidget {
    key: Key,
    top_k: u32,
    is_locked: bool,
    on_action: EventHandler<GraphAction>,
}

roots!(TopWidget);

impl TopWidget {
    #[track_caller]
    pub fn new() -> Self {
        Self {
            key: Key::here(),
            top_k: 0,
            is_locked: false,
            on_action: Callback::new(|_| {}),
        }
    }

    pub fn top_k(mut self, top_k: u32) -> Self {
        self.top_k = top_k;
        self
    }

    pub fn is_locked(mut self, is_locked: bool) -> Self {
        self.is_locked = is_locked;
        self
    }

    pub fn on_action(mut self, on_action: impl Fn(GraphAction) + 'static) -> Self {
        self.on_action = Callback::new(on_action);
        self
    }
}

impl RenderRoots for TopWidget {
    fn render_roots(self, _: &mut Window, _: &mut App) -> Roots {
        let Self {
            top_k,
            is_locked,
            on_action,
            ..
        } = self;

        let is_lowest = top_k <= TOP_K.min;
        let is_highest = top_k >= TOP_K.max;
        let cannot_lower = is_locked || is_lowest;
        let cannot_raise = is_locked || is_highest;
        let lower = {
            let on_action = on_action.clone();
            let top_k = top_k.clone();
            move |_: ClickEvent| {
                let fewer = top_k.saturating_sub(1);
                let change = ParamsChange::TopK(fewer);
                on_action.call(GraphAction::ParamsChanged(change));
            }
        };
        let raise = {
            let top_k = top_k.clone();
            move |_: ClickEvent| {
                let more = top_k + 1;
                let change = ParamsChange::TopK(more);
                on_action.call(GraphAction::ParamsChanged(change));
            }
        };
        Roots::new()
            .child(
                div()
                    .look(
                        Look::new()
                            .text_color(theme().muted_foreground)
                            .flex_1()
                            .text_xs()
                            .line_height(rems(1.0)),
                    )
                    .child("Passages"),
            )
            .child(
                Button::new()
                    .look(Look::new().size_6())
                    .r#type("button")
                    .variant(ButtonVariant::Outline)
                    .size(ButtonSize::IconSm)
                    .aria_label("One passage fewer")
                    .disabled(cannot_lower)
                    .focusable_when_disabled(true)
                    .on_click(lower)
                    .child(MinusIcon::new().look(Look::new().size_3p5())),
            )
            .child(
                div()
                    .look(
                        Look::new()
                            .w_5()
                            .text_center()
                            .text_xs()
                            .line_height(rems(1.0))
                            .font_weight(FontWeight::MEDIUM),
                    )
                    .aria_label("Passages to keep")
                    .child(MotionNumber::new().value(f64::from(top_k))),
            )
            .child(
                Button::new()
                    .look(Look::new().size_6())
                    .r#type("button")
                    .variant(ButtonVariant::Outline)
                    .size(ButtonSize::IconSm)
                    .aria_label("One passage more")
                    .disabled(cannot_raise)
                    .focusable_when_disabled(true)
                    .on_click(raise)
                    .child(PlusIcon::new().look(Look::new().size_3p5())),
            )
    }
}

struct PromptWidget {
    key: Key,
    title: &'static str,
    prompt: String,
    is_locked: bool,
    on_action: EventHandler<GraphAction>,
}

component!(PromptWidget);

impl PromptWidget {
    #[track_caller]
    pub fn new() -> Self {
        Self {
            key: Key::here(),
            title: "",
            prompt: String::new(),
            is_locked: false,
            on_action: Callback::new(|_| {}),
        }
    }

    pub fn title(mut self, title: &'static str) -> Self {
        self.title = title;
        self
    }

    pub fn prompt(mut self, prompt: impl Into<String>) -> Self {
        self.prompt = prompt.into();
        self
    }

    pub fn is_locked(mut self, is_locked: bool) -> Self {
        self.is_locked = is_locked;
        self
    }

    pub fn on_action(mut self, on_action: impl Fn(GraphAction) + 'static) -> Self {
        self.on_action = Callback::new(on_action);
        self
    }
}

impl RenderOnce for PromptWidget {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self {
            title,
            prompt,
            is_locked,
            on_action,
            ..
        } = self;

        let field_label = format!("Question for {title}");
        let change = move |text: String| {
            let change = ParamsChange::Prompt(text);
            on_action.call(GraphAction::ParamsChanged(change));
        };
        Input::new()
            .size(ControlSize::Sm)
            .value(prompt)
            .disabled(is_locked)
            .aria_label(field_label)
            .placeholder("Ask the help center")
            .on_value_change(change)
    }
}

fn widget_of(
    window: &mut Window,
    cx: &mut App,
    id: NodeId,
    params: &Params,
    is_locked: bool,
    on_action: EventHandler<GraphAction>,
) -> Roots {
    let title = node_of(id).title;
    match id {
        NodeId::Split => SizeWidget::new()
            .title(title)
            .chunk_size(params.chunk_size)
            .is_locked(is_locked)
            .on_action(move |event| on_action.call(event))
            .roots(window, cx),
        NodeId::Embed => Roots::new().child(
            ModelWidget::new()
                .title(title)
                .model(params.model.value())
                .is_locked(is_locked)
                .on_action(move |event| on_action.call(event)),
        ),
        NodeId::Search => TopWidget::new()
            .top_k(params.top_k)
            .is_locked(is_locked)
            .on_action(move |event| on_action.call(event))
            .roots(window, cx),
        NodeId::Answer => Roots::new().child(
            PromptWidget::new()
                .title(title)
                .prompt(params.prompt.clone())
                .is_locked(is_locked)
                .on_action(move |event| on_action.call(event)),
        ),
        NodeId::Load => Roots::new().child(
            div()
                .look(
                    Look::new()
                        .text_color(theme().muted_foreground)
                        .truncate()
                        .text_xs()
                        .line_height(rems(1.0)),
                )
                .child("Source · Help center"),
        ),
    }
}

fn message_of(run: &NodeRun) -> String {
    run.message.clone().unwrap_or_default()
}

fn preview_of(
    id: NodeId,
    run: &NodeRun,
    is_stale: bool,
    is_retry_pressed: bool,
    on_run: EventHandler<()>,
) -> AnyElement {
    if run.status == RunStatus::Running {
        let working_line = node_of(id).working_line;
        return div()
            .look(
                Look::new()
                    .text_color(theme().muted_foreground)
                    .text_xs()
                    .line_height(rems(1.0)),
            )
            .child(working_line)
            .into_any_element();
    }
    if run.status == RunStatus::Failed {
        let pressed = pressed_quiet_of(is_retry_pressed);
        let retry_look = cn([Look::new().h_6().flex_shrink_0().px_2(), pressed]);
        let message = message_of(run);
        return div()
            .look(Look::new().flex().items_start().gap_2())
            .child(
                div()
                    .look(
                        Look::new()
                            .text_color(theme().destructive_ink)
                            .line_clamp(2)
                            .min_w_0()
                            .flex_1()
                            .text_xs()
                            .line_height(rems(1.0)),
                    )
                    .child(message),
            )
            .child(
                html::tag().on_pointer_down(|_| stop_propagation()).child(
                    Button::new()
                        .look(retry_look)
                        .r#type("button")
                        .size(ButtonSize::Sm)
                        .variant(ButtonVariant::Outline)
                        .on_click(move |_| on_run.call(()))
                        .child("Retry"),
                ),
            )
            .into_any_element();
    }
    if run.status == RunStatus::Skipped {
        let message = message_of(run);
        return div()
            .look(
                Look::new()
                    .text_color(theme().muted_foreground)
                    .text_xs()
                    .line_height(rems(1.0)),
            )
            .child(message)
            .into_any_element();
    }
    let Some(result) = run.result.as_ref() else {
        return div()
            .look(
                Look::new()
                    .text_color(theme().muted_foreground)
                    .text_xs()
                    .line_height(rems(1.0)),
            )
            .child("Not run yet")
            .into_any_element();
    };
    let tone = cn([
        Look::new()
            .flex()
            .flex_col()
            .transition(Moves::OPACITY, 200, Curve::Default),
        stale_tone_of(is_stale),
    ]);
    let lines = result.lines.join(", ");
    div()
        .look(tone)
        .child(
            html::inline()
                .look(
                    Look::new()
                        .text_size(px(13.0))
                        .line_height(rems(1.25))
                        .font_weight(FontWeight::MEDIUM)
                        .tabular(),
                )
                .child(result.headline.clone())
                .when(is_stale, |parent| {
                    parent.child(div().look(Look::new().sr_only()).child(", out of date"))
                }),
        )
        .child(
            div()
                .look(
                    Look::new()
                        .text_color(theme().muted_foreground)
                        .line_clamp(2)
                        .text_xs()
                        .line_height(rems(1.0)),
                )
                .child(lines),
        )
        .into_any_element()
}

fn source_word_of(source_id: Option<NodeId>) -> String {
    let Some(id) = source_id else {
        return "Not connected".to_string();
    };
    let title = node_of(id).title;
    format!("Fed by {title}")
}

struct InputPort {
    key: Key,
    id: NodeId,
    port_type: PortType,
    place: NodePlace,
    wires: Vec<Wire>,
    source_id: Option<NodeId>,
    is_locked: bool,
    on_action: EventHandler<GraphAction>,
}

component!(InputPort);

impl InputPort {
    #[track_caller]
    pub fn new(id: NodeId, port_type: PortType, place: NodePlace, wires: Vec<Wire>) -> Self {
        Self {
            key: Key::here(),
            id,
            port_type,
            place,
            wires,
            source_id: None,
            is_locked: false,
            on_action: Callback::new(|_| {}),
        }
    }

    pub fn source_id(mut self, source_id: NodeId) -> Self {
        self.source_id = Some(source_id);
        self
    }

    pub fn is_locked(mut self, is_locked: bool) -> Self {
        self.is_locked = is_locked;
        self
    }

    pub fn on_action(mut self, on_action: impl Fn(GraphAction) + 'static) -> Self {
        self.on_action = Callback::new(on_action);
        self
    }
}

impl RenderOnce for InputPort {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self {
            id,
            port_type,
            place,
            wires,
            source_id,
            is_locked,
            on_action,
            ..
        } = self;

        let node = node_of(id);
        let choose = {
            let id = id.clone();
            move |next: String| {
                let others = NODES.iter().filter(|candidate| candidate.id != id);
                let mut found = others.filter(|candidate| candidate.key == next);
                if let Some(source) = found.next() {
                    on_action.call(GraphAction::Connected {
                        from: source.id,
                        to: id,
                    });
                    return;
                }
                on_action.call(GraphAction::Disconnected { to: id });
            }
        };
        let word = type_word_of(port_type);
        let source = source_word_of(source_id);
        let trigger_label = format!("Input of {}: {word}. {source}", node.title);
        let port = place.input.unwrap_or(place.output);
        let trigger_style = port_style_of(port, &place);
        let picked = source_id.map(|source| node_of(source).key);
        let picked = picked.unwrap_or(NOTHING);
        let trigger_look = cn([
            port_look(),
            Look::new()
                .relative()
                .cursor_pointer()
                .focus_visible(|look| look.ring(px(2.0), theme().ring)),
        ]);
        let dot_style = dot_style_of(port_type);
        let others = NODES.iter().filter(|candidate| candidate.id != id);
        let items = others.map(|candidate| {
            let refusal = refusal_of(&wires, candidate.id, id);
            let is_refused = refusal.is_some();
            let output_word = type_word_of(candidate.output);
            DropdownMenuRadioItem::new()
                .key(candidate.key)
                .value(candidate.key)
                .disabled(is_refused)
                .child(candidate.title)
                .child(DropdownMenuShortcut::new().child(output_word))
                .into_any_element()
        });
        let menu = DropdownMenu::new()
            .child(
                DropdownMenuTrigger::new()
                    .look(trigger_look)
                    .disabled(is_locked)
                    .aria_label(trigger_label)
                    .child(div().look(cn([dot_style, dot_look()]))),
            )
            .child(
                DropdownMenuContent::new()
                    .look(Look::new().min_w(rems(15.0)))
                    .child(DropdownMenuLabel::new().child(format!("Feed {} from", node.title)))
                    .child(
                        DropdownMenuRadioGroup::new()
                            .value(picked)
                            .on_value_change(choose)
                            .children(items)
                            .child(DropdownMenuRadioItem::new().value(NOTHING).child("Nothing")),
                    ),
            );
        html::tag()
            .look(cn([Look::new().absolute().top_0().left_0(), trigger_style]))
            .on_pointer_down(|_| stop_propagation())
            .child(menu)
    }
}

fn spoken_of(id: NodeId, status: RunStatus, source_id: Option<NodeId>) -> String {
    let node = node_of(id);
    let word = status_word_of(status);
    if node.input.is_none() {
        return format!("{}. {word}", node.title);
    }
    let source = source_word_of(source_id);
    format!("{}. {source}. {word}", node.title)
}

pub struct NodeCard {
    key: Key,
    id: NodeId,
    place: NodePlace,
    run: NodeRun,
    params: Params,
    wires: Vec<Wire>,
    source_id: Option<NodeId>,
    signature: String,
    aim: Aim,
    is_output_held: bool,
    is_locked: bool,
    is_retry_pressed: bool,
    on_action: EventHandler<GraphAction>,
    on_run: EventHandler<()>,
    on_reveal: EventHandler<NodeId>,
}

component!(NodeCard);

#[allow(dead_code)]
impl NodeCard {
    #[track_caller]
    pub fn new(
        id: NodeId,
        place: NodePlace,
        run: NodeRun,
        params: Params,
        wires: Vec<Wire>,
        aim: Aim,
    ) -> Self {
        Self {
            key: Key::here(),
            id,
            place,
            run,
            params,
            wires,
            source_id: None,
            signature: String::new(),
            aim,
            is_output_held: false,
            is_locked: false,
            is_retry_pressed: false,
            on_action: Callback::new(|_| {}),
            on_run: Callback::new(|_| {}),
            on_reveal: Callback::new(|_| {}),
        }
    }

    pub fn source_id(mut self, source_id: NodeId) -> Self {
        self.source_id = Some(source_id);
        self
    }

    pub fn signature(mut self, signature: impl Into<String>) -> Self {
        self.signature = signature.into();
        self
    }

    pub fn is_output_held(mut self, is_output_held: bool) -> Self {
        self.is_output_held = is_output_held;
        self
    }

    pub fn is_locked(mut self, is_locked: bool) -> Self {
        self.is_locked = is_locked;
        self
    }

    pub fn is_retry_pressed(mut self, is_retry_pressed: bool) -> Self {
        self.is_retry_pressed = is_retry_pressed;
        self
    }

    pub fn on_action(mut self, on_action: impl Fn(GraphAction) + 'static) -> Self {
        self.on_action = Callback::new(on_action);
        self
    }

    pub fn on_run(mut self, on_run: impl Fn(()) + 'static) -> Self {
        self.on_run = Callback::new(on_run);
        self
    }

    pub fn on_reveal(mut self, on_reveal: impl Fn(NodeId) + 'static) -> Self {
        self.on_reveal = Callback::new(on_reveal);
        self
    }
}

impl RenderOnce for NodeCard {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            id,
            place,
            run,
            params,
            wires,
            source_id,
            signature,
            aim,
            is_output_held,
            is_locked,
            is_retry_pressed,
            on_action,
            on_run,
            on_reveal,
            ..
        } = self;

        let node = node_of(id);
        let label = spoken_of(id, run.status, source_id);
        let rect = place.rect;
        let card_style = Look::new().translate(px(rect.x as f32), px(rect.y as f32));
        let status_ring = status_ring_of(run.status);
        let aim_ring = aim_ring_of(aim);
        let own_card_look = cn([card_look(), status_ring, aim_ring]);
        let is_stale = run.signature.as_ref() != Some(&signature);
        let output_style = port_style_of(place.output, &place);
        let held = held_dot_of(is_output_held);
        let output_dot = cn([dot_look(), held]);
        let output_dot_style = dot_style_of(node.output);
        let own_port_look = cn([port_look(), Look::new().cursor_crosshair()]);
        html::tag()
            .look(cn([
                card_style,
                Look::new()
                    .absolute()
                    .top_0()
                    .left_0()
                    .h(px(168.0))
                    .w(px(216.0)),
            ]))
            .role(Role::Group)
            .aria_label(label)
            .on_focus_in({
                let id = id.clone();
                move |_| on_reveal.call(id)
            })
            .child(
                div()
                    .look(own_card_look)
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .text_color(theme().muted_foreground)
                                    .flex()
                                    .h_5()
                                    .items_center()
                                    .gap_1p5()
                                    .text_size(px(11.0)),
                            )
                            .when_some(node.input, |parent, input| {
                                parent
                                    .child(TypeMark::new(input))
                                    .child(ArrowRightIcon::new().look(Look::new().size_3()))
                            })
                            .child(TypeMark::new(node.output)),
                    )
                    .child(
                        div()
                            .look(Look::new().mt_1().flex().h_7().items_center().gap_2())
                            .child(
                                div()
                                    .look(
                                        Look::new()
                                            .keycap_3d()
                                            .text_color(theme().muted_foreground)
                                            .flex()
                                            .size_6()
                                            .flex_shrink_0()
                                            .items_center()
                                            .justify_center()
                                            .rounded(theme().radius_md),
                                    )
                                    .child(glyph_of(id)),
                            )
                            .child(
                                div()
                                    .look(
                                        Look::new()
                                            .min_w_0()
                                            .flex_1()
                                            .truncate()
                                            .text_size(px(13.0))
                                            .font_weight(FontWeight::MEDIUM),
                                    )
                                    .child(node.title),
                            )
                            .child(StatusMark::new(run.status).ms(node.run_ms)),
                    )
                    .child(
                        html::tag()
                            .look(Look::new().mt_1p5().flex().h_8().items_center().gap_2())
                            .on_pointer_down(|_| stop_propagation())
                            .children(widget_of(
                                window,
                                cx,
                                id,
                                &params,
                                is_locked,
                                on_action.clone(),
                            )),
                    )
                    .child(
                        div()
                            .look(Look::new().mt_2().h(px(46.0)).overflow_hidden())
                            .child(preview_of(id, &run, is_stale, is_retry_pressed, on_run)),
                    ),
            )
            .when_some(node.input, |parent, input| {
                parent.child(
                    InputPort::new(id, input, place, wires)
                        .when_some(source_id, |parent, source_id| parent.source_id(source_id))
                        .is_locked(is_locked)
                        .on_action(move |event| on_action.call(event)),
                )
            })
            .child(
                div()
                    .look(cn([own_port_look, output_style]))
                    .child(div().look(cn([output_dot_style, output_dot]))),
            )
    }
}
