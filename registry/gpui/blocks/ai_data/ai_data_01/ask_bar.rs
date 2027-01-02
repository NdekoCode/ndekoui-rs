use gpui::Role;
use ndekoui_gpui::control::prevent_default;
use ndekoui_gpui::icons::XIcon;
use ndekoui_gpui::motion::{
    CubicBezier, PresenceMode, PresenceMotion, PresenceRow, Target, Transition, use_layout_slide,
    use_presence_list, use_row_presence,
};
use ndekoui_gpui::prelude::*;
use ndekoui_gpui::text_field::FormEvent;
use ndekoui_gpui::{control, html};

use crate::components::lib::demonstration::{pressed_quiet_of, pressed_solid_of};
use crate::components::lib::motion_presets::{EASE_OUT_STRONG, spring_of};
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::components::ui::chat_motion::Fold;
use crate::components::ui::input::Input;

use super::ask::{ASK_EXAMPLE, ASK_FAILED_LINE, Filter, FilterKind, filter_label_of};

fn chip_look() -> Look {
    Look::new()
        .chip_3d(theme().primary)
        .flex()
        .h_7()
        .max_w_full()
        .items_center()
        .gap_0p5()
        .rounded(theme().radius_md)
        .pl_2()
        .pr_0p5()
        .text_xs()
        .line_height(rems(1.0))
        .font_weight(FontWeight::MEDIUM)
        .whitespace_nowrap()
}

fn chip_remove_look() -> Look {
    Look::new()
        .flex()
        .size_6()
        .flex_shrink_0()
        .cursor_pointer()
        .items_center()
        .justify_center()
        .rounded(theme().radius_sm)
        .opacity(0.7)
        .transition(
            Moves::OPACITY | Moves::COLORS | Moves::MOVE,
            150,
            Curve::Default,
        )
        .hover(|look| look.bg(theme().foreground.opacity(0.08)).opacity(1.0))
        .focus_visible(|look| look.ring(px(3.0), theme().ring.opacity(0.25)).opacity(1.0))
}

const LANDING_STAGGER: f64 = 0.06;

const LAND: Transition = Transition::tween(0.3, EASE_OUT_STRONG);

const LEAVE: Transition = Transition::tween(0.12, EASE_OUT_STRONG);

const DEFAULT_FADE: Transition = Transition::tween(0.3, CubicBezier::new(0.25, 0.1, 0.35, 1.0));

const CHIP_FADE: PresenceMotion = PresenceMotion {
    initial: Target {
        opacity: Some(0.0),
        ..Target::NONE
    },
    animate: Target {
        opacity: Some(1.0),
        ..Target::NONE
    },
    exit: Target {
        opacity: Some(0.0),
        ..Target::NONE
    },
    transition: DEFAULT_FADE,
    delay: 0.0,
    exit_transition: LEAVE,
    exit_delay: 0.0,
};

const CHIP_LANDING: PresenceMotion = PresenceMotion {
    initial: Target {
        opacity: Some(0.0),
        scale: Some(1.04),
        ..Target::NONE
    },
    animate: Target {
        opacity: Some(1.0),
        scale: Some(1.0),
        ..Target::NONE
    },
    exit: Target {
        opacity: Some(0.0),
        scale: Some(0.96),
        ..Target::NONE
    },
    transition: LAND,
    delay: 0.0,
    exit_transition: LEAVE,
    exit_delay: 0.0,
};

fn chip_presence_of(should_reduce_motion: bool, order: usize) -> PresenceMotion {
    if should_reduce_motion {
        return CHIP_FADE;
    }
    let delay = order as f64 * LANDING_STAGGER;
    PresenceMotion {
        delay,
        ..CHIP_LANDING
    }
}

fn placement_of(filters: &[Filter]) -> String {
    let names: Vec<&str> = filters.iter().map(|filter| filter.kind().name()).collect();
    names.join(" ")
}

fn order_of(filters: &[Filter], kind: FilterKind) -> usize {
    let found = filters.iter().position(|filter| filter.kind() == kind);
    found.unwrap_or_default()
}

struct FilterChip {
    key: Key,
    filter: Filter,
    order: usize,
    presence: PresenceRow,
    pressed: Option<&'static str>,
    on_remove: EventHandler<FilterKind>,
}

component!(FilterChip);

impl FilterChip {
    #[track_caller]
    pub fn new(filter: Filter, presence: PresenceRow) -> Self {
        Self {
            key: Key::here(),
            filter,
            order: 0,
            presence,
            pressed: None,
            on_remove: Callback::new(|_| {}),
        }
    }

    pub fn order(mut self, order: usize) -> Self {
        self.order = order;
        self
    }

    pub fn pressed(mut self, pressed: Option<&'static str>) -> Self {
        self.pressed = pressed;
        self
    }

    pub fn on_remove(mut self, on_remove: impl Fn(FilterKind) + 'static) -> Self {
        self.on_remove = Callback::new(on_remove);
        self
    }
}

impl RenderOnce for FilterChip {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            filter,
            order,
            presence,
            pressed,
            on_remove,
            ..
        } = self;

        let should_reduce_motion = use_prefers_reduced_motion(window, cx);
        let motion = chip_presence_of(should_reduce_motion(), order);
        let presence = use_row_presence(window, cx, presence, motion);
        let kind = filter.kind();
        let label = filter_label_of(&filter);
        let press_key = format!("chip-{}", kind.name());
        let is_pressed = pressed == Some(press_key.as_str());
        let remove_look = cn([chip_remove_look(), pressed_quiet_of(is_pressed)]);
        div()
            .look(cn([Look::new().max_w_full(), presence.look()]))
            .child(
                div()
                    .look(chip_look())
                    .child(
                        div()
                            .look(Look::new().min_w_0().truncate())
                            .child(label.clone()),
                    )
                    .child(
                        html::button()
                            .look(remove_look)
                            .data(format!("filter-remove={}", kind.name()), true)
                            .aria_label(format!("Remove the filter {label}"))
                            .on_click(move |_| on_remove.call(kind))
                            .child(XIcon::new().look(Look::new().size_3p5())),
                    ),
            )
            .carried(presence)
    }
}

pub struct AskBar {
    key: Key,
    question: String,
    has_ask_failed: bool,
    filters: Vec<Filter>,
    pressed: Option<&'static str>,
    on_type: EventHandler<String>,
    on_ask: EventHandler<()>,
    on_remove: EventHandler<FilterKind>,
    on_clear: EventHandler<()>,
}

component!(AskBar);

#[allow(dead_code)]
impl AskBar {
    #[track_caller]
    pub fn new(filters: Vec<Filter>) -> Self {
        Self {
            key: Key::here(),
            question: String::new(),
            has_ask_failed: false,
            filters,
            pressed: None,
            on_type: Callback::new(|_| {}),
            on_ask: Callback::new(|_| {}),
            on_remove: Callback::new(|_| {}),
            on_clear: Callback::new(|_| {}),
        }
    }

    pub fn question(mut self, question: impl Into<String>) -> Self {
        self.question = question.into();
        self
    }

    pub fn has_ask_failed(mut self, has_ask_failed: bool) -> Self {
        self.has_ask_failed = has_ask_failed;
        self
    }

    pub fn pressed(mut self, pressed: Option<&'static str>) -> Self {
        self.pressed = pressed;
        self
    }

    pub fn on_type(mut self, on_type: impl Fn(String) + 'static) -> Self {
        self.on_type = Callback::new(on_type);
        self
    }

    pub fn on_ask(mut self, on_ask: impl Fn(()) + 'static) -> Self {
        self.on_ask = Callback::new(on_ask);
        self
    }

    pub fn on_remove(mut self, on_remove: impl Fn(FilterKind) + 'static) -> Self {
        self.on_remove = Callback::new(on_remove);
        self
    }

    pub fn on_clear(mut self, on_clear: impl Fn(()) + 'static) -> Self {
        self.on_clear = Callback::new(on_clear);
        self
    }
}

impl RenderOnce for AskBar {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            question,
            has_ask_failed,
            filters,
            pressed,
            on_type,
            on_ask,
            on_remove,
            on_clear,
            ..
        } = self;

        let field_id = use_id(window, cx);
        let label_for = field_id.clone();
        let should_reduce_motion = use_prefers_reduced_motion(window, cx);
        let reduce = should_reduce_motion();
        let slide = use_layout_slide(window, cx);
        let placement = placement_of(&filters);
        let travel = spring_of(reduce);
        slide.follow(&placement, &travel, reduce);
        let list = use_presence_list(window, cx, &filters, Filter::kind, PresenceMode::PopLayout);
        let rows = list.rows();
        let chips: Vec<(&'static str, usize, PresenceRow, Filter)> = rows
            .into_iter()
            .map(|row| {
                let order = order_of(&filters, row.key);
                (row.key.name(), order, row.presence, row.item)
            })
            .collect();
        let has_filters = !filters.is_empty();
        let is_ask_pressed = pressed == Some("ask");
        let ask_look = cn([
            Look::new().flex_shrink_0(),
            pressed_solid_of(is_ask_pressed),
        ]);
        let ask = move |_: FormEvent| {
            prevent_default();
            on_ask.call(());
        };
        div()
            .look(Look::new().flex().flex_col().gap_2())
            .role(Role::Region)
            .aria_label("Ask the table")
            .child(
                control::form(
                    ask,
                    div()
                        .look(Look::new().flex().flex_col().gap_1p5())
                        .child(
                            div()
                                .look(Look::new().flex().items_center().gap_2())
                                .child(
                                    html::label()
                                        .look(
                                            Look::new()
                                                .text_color(theme().muted_foreground)
                                                .flex_shrink_0()
                                                .text_size(px(13.0)),
                                        )
                                        .r#for(label_for)
                                        .child("Show me"),
                                )
                                .child(
                                    Input::new()
                                        .id(field_id)
                                        .data("ask-field", true)
                                        .placeholder(ASK_EXAMPLE)
                                        .value(question)
                                        .aria_invalid(has_ask_failed)
                                        .on_value_change(move |event| on_type.call(event)),
                                )
                                .child(
                                    Button::new().look(ask_look).r#type("submit").child("Ask"),
                                ),
                        )
                        .child(
                            Fold::new()
                                .open(has_ask_failed)
                                .child(
                                    div()
                                        .look(
                                            Look::new()
                                                .text_color(theme().destructive_ink)
                                                .text_xs()
                                                .line_height(rems(1.0)),
                                        )
                                        .child(ASK_FAILED_LINE),
                                ),
                        ),
                ),
            )
            .child(
                div()
                    .look(
                        Look::new()
                            .flex()
                            .min_h_7()
                            .flex_wrap()
                            .items_center()
                            .gap_x_2()
                            .gap_y_1p5(),
                    )
                    .when(
                        !has_filters,
                        |parent| {
                            parent
                                .child(
                                    div()
                                        .look(
                                            Look::new()
                                                .text_color(theme().muted_foreground)
                                                .text_xs()
                                                .line_height(rems(1.0)),
                                        )
                                        .child(
                                            "Name a plan, a region, seats over or under a number, or what renews this quarter",
                                        ),
                                )
                        },
                    )
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .relative()
                                    .flex()
                                    .flex_wrap()
                                    .items_center()
                                    .gap_1p5(),
                            )
                            .role(Role::List)
                            .aria_label("Filters")
                            .children(
                                chips
                                    .into_iter()
                                    .map(|(name, order, presence, filter)| {
                                        FilterChip::new(filter, presence)
                                            .key(name)
                                            .order(order)
                                            .pressed(pressed)
                                            .on_remove({
                                                let on_remove = on_remove.clone();
                                                move |event| on_remove.call(event)
                                            })
                                    }),
                            ),
                    )
                    .when(
                        has_filters,
                        |parent| {
                            parent
                                .child(
                                    Button::new()
                                        .look(Look::new().text_color(theme().muted_foreground))
                                        .r#type("button")
                                        .variant(ButtonVariant::Ghost)
                                        .size(ButtonSize::Sm)
                                        .on_click(move |_| on_clear.call(()))
                                        .child("Clear filters"),
                                )
                        },
                    ),
            )
    }
}
