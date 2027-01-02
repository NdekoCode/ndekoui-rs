use ndekoui_gpui::control::prevent_default;
use ndekoui_gpui::icons::{PencilIcon, PlusIcon};
use ndekoui_gpui::prelude::*;
use ndekoui_gpui::text_field::FormEvent;
use ndekoui_gpui::{control, html};

use crate::components::lib::recipes::ControlSize;
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant, button_variants};
use crate::components::ui::input::Input;
use crate::components::ui::popover::{
    InitialFocusTarget, InteractionType, OpenChangeReason, Popover, PopoverClose, PopoverContent,
    PopoverTrigger,
};

use super::member_parts::{DurationFigure, format_duration};

fn value_field_look() -> Look {
    Look::new()
        .group("estimate")
        .flex()
        .h_6()
        .cursor_pointer()
        .items_center()
        .gap_1p5()
        .rounded(theme().radius_md)
        .px_2()
        .text_size(px(13.0))
        .font_weight(FontWeight::MEDIUM)
        .tabular()
        .hairline_border()
        .border_dashed()
        .border_color(theme().foreground.opacity(0.2))
        .transition(Moves::COLORS, 150, Curve::Default)
        .hover(|look| look.border_color(theme().foreground.opacity(0.35)))
        .focus_visible(|look| look.ring(px(3.0), theme().ring.opacity(0.25)))
        .active(|look| look.bg(theme().foreground.opacity(0.05)))
        .when_data("popup-open", |look| {
            look.border_color(theme().foreground.opacity(0.3))
        })
}

const PRESETS: [u32; 5] = [30, 60, 120, 240, 480];

const MAX_HOURS: u32 = 99;

const MINUTES_PER_HOUR: u32 = 60;

#[derive(Clone, Debug, PartialEq, Eq)]
struct Draft {
    hours: String,
    minutes: String,
}

fn draft_of(total_minutes: u32) -> Draft {
    let hours = total_minutes / MINUTES_PER_HOUR;
    let minutes = total_minutes % MINUTES_PER_HOUR;
    Draft {
        hours: hours.to_string(),
        minutes: minutes.to_string(),
    }
}

fn whole_number_of(text: &str) -> i64 {
    let trimmed = text.trim_start();
    let is_negative = trimmed.starts_with('-');
    let unsigned = trimmed.trim_start_matches(['-', '+']);
    let leading = unsigned.chars().take_while(char::is_ascii_digit);
    let digits: String = leading.collect();
    let value = digits.parse::<i64>().unwrap_or(0);
    if is_negative {
        return -value;
    }
    value
}

fn clamped_of(text: &str, max: u32) -> u32 {
    let value = whole_number_of(text);
    let upper = i64::from(max);
    let clamped = value.clamp(0, upper);
    u32::try_from(clamped).unwrap_or(0)
}

fn minutes_of(draft: &Draft) -> u32 {
    let hours = clamped_of(&draft.hours, MAX_HOURS);
    let minutes = clamped_of(&draft.minutes, MINUTES_PER_HOUR - 1);
    let hour_minutes = hours * MINUTES_PER_HOUR;
    hour_minutes + minutes
}

fn preset_label_of(minutes: u32) -> String {
    if minutes < MINUTES_PER_HOUR {
        return format!("{minutes}m");
    }
    let hours = minutes / MINUTES_PER_HOUR;
    format!("{hours}h")
}

fn trigger_look_of(has_estimate: bool) -> Look {
    if has_estimate {
        return value_field_look();
    }
    cn([
        value_field_look(),
        Look::new().text_color(theme().muted_foreground),
    ])
}

pub struct EstimateField {
    key: Key,
    minutes: u32,
    task_number: &'static str,
    on_change: EventHandler<u32>,
}

component!(EstimateField);
ndekoui_gpui::default_new!(EstimateField);

#[allow(dead_code)]
impl EstimateField {
    #[track_caller]
    pub fn new() -> Self {
        Self {
            key: Key::here(),
            minutes: 0,
            task_number: "",
            on_change: Callback::new(|_| {}),
        }
    }

    pub fn minutes(mut self, minutes: u32) -> Self {
        self.minutes = minutes;
        self
    }

    pub fn task_number(mut self, task_number: &'static str) -> Self {
        self.task_number = task_number;
        self
    }

    pub fn on_change(mut self, on_change: impl Fn(u32) + 'static) -> Self {
        self.on_change = Callback::new(on_change);
        self
    }
}

impl RenderOnce for EstimateField {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            minutes,
            task_number,
            on_change,
            ..
        } = self;

        let is_open = use_signal(window, cx, || false);
        let draft = use_signal(window, cx, || draft_of(minutes));
        let hours_id = use_id(window, cx);
        let minutes_id = use_id(window, cx);
        let has_estimate = minutes > 0;
        let duration = format_duration(minutes);
        let trigger_label = format!("Estimate of {task_number}: {duration}. Edit");
        let trigger_look = trigger_look_of(has_estimate);
        let ghost_look = button_variants(ButtonVariant::Ghost, ButtonSize::Sm);
        let cancel_look = cn([ghost_look, Look::new().ml_auto()]);
        let typed = draft();
        let change_open = {
            let draft = draft.clone();
            let is_open = is_open.clone();
            let minutes = minutes.clone();
            let on_change = on_change.clone();
            move |(next_open, reason): (bool, OpenChangeReason)| {
                if next_open {
                    draft.set(draft_of(minutes));
                    is_open.set(true);
                    return;
                }
                let keeps_draft = reason == OpenChangeReason::OutsidePress;
                if keeps_draft {
                    let saved = minutes_of(&draft.peek());
                    on_change.call(saved);
                }
                is_open.set(false);
            }
        };
        let focus_target = hours_id.clone();
        let focus_hours = use_callback(window, cx, move |_: Option<InteractionType>| {
            let target_id = focus_target.clone();
            InitialFocusTarget::Element(target_id)
        });
        let save = {
            let draft = draft.clone();
            let is_open = is_open.clone();
            let on_change = on_change.clone();
            move |_: FormEvent| {
                prevent_default();
                let saved = minutes_of(&draft.peek());
                on_change.call(saved);
                is_open.set(false);
            }
        };
        let clear = {
            let is_open = is_open.clone();
            move |_| {
                on_change.call(0);
                is_open.set(false);
            }
        };
        Popover::new()
            .open(is_open())
            .on_open_change(change_open)
            .child(
                PopoverTrigger::new()
                    .look(trigger_look)
                    .aria_label(trigger_label)
                    .map(|parent| {
                        if has_estimate {
                            return parent.child(DurationFigure::new().minutes(minutes)).child(
                                PencilIcon::new().look(
                                    Look::new().text_color(theme().muted_foreground).size_3(),
                                ),
                            );
                        }
                        parent
                            .child(PlusIcon::new().look(Look::new().size_3()))
                            .child("Estimate")
                    }),
            )
            .child(
                PopoverContent::new()
                    .look(Look::new().w_64().p_3())
                    .initial_focus(Callback::new(move |event| focus_hours.call(event)))
                    .child(control::form(
                        save,
                        div()
                            .look(Look::new().flex().flex_col().gap_3())
                            .child(
                                div()
                                    .look(
                                        Look::new()
                                            .text_color(theme().muted_foreground)
                                            .text_xs()
                                            .line_height(rems(1.0))
                                            .font_weight(FontWeight::MEDIUM),
                                    )
                                    .child(format!("Estimate of {task_number}")),
                            )
                            .child(
                                div()
                                    .look(Look::new().flex().items_center().gap_2())
                                    .child(
                                        html::label()
                                            .look(Look::new().sr_only())
                                            .r#for(hours_id.clone())
                                            .child("Hours"),
                                    )
                                    .child(
                                        Input::new()
                                            .look(Look::new().w_16().tabular())
                                            .id(hours_id.clone())
                                            .r#type("number")
                                            .size(ControlSize::Sm)
                                            .value(typed.hours.clone())
                                            .on_value_change({
                                                let draft = draft.clone();
                                                move |text: String| draft.write().hours = text
                                            }),
                                    )
                                    .child(
                                        div()
                                            .look(
                                                Look::new()
                                                    .text_color(theme().muted_foreground)
                                                    .text_xs()
                                                    .line_height(rems(1.0)),
                                            )
                                            .child("h"),
                                    )
                                    .child(
                                        html::label()
                                            .look(Look::new().sr_only())
                                            .r#for(minutes_id.clone())
                                            .child("Minutes"),
                                    )
                                    .child(
                                        Input::new()
                                            .look(Look::new().w_16().tabular())
                                            .id(minutes_id.clone())
                                            .r#type("number")
                                            .data("step", true)
                                            .size(ControlSize::Sm)
                                            .value(typed.minutes.clone())
                                            .on_value_change({
                                                let draft = draft.clone();
                                                move |text: String| draft.write().minutes = text
                                            }),
                                    )
                                    .child(
                                        div()
                                            .look(
                                                Look::new()
                                                    .text_color(theme().muted_foreground)
                                                    .text_xs()
                                                    .line_height(rems(1.0)),
                                            )
                                            .child("m"),
                                    ),
                            )
                            .child(div().look(Look::new().flex().flex_wrap().gap_1()).children(
                                PRESETS.into_iter().map(|preset| {
                                    Button::new()
                                        .key(preset.to_string())
                                        .look(Look::new().tabular())
                                        .r#type("button")
                                        .variant(ButtonVariant::Secondary)
                                        .size(ButtonSize::Sm)
                                        .on_click({
                                            let draft = draft.clone();
                                            let preset = preset.clone();
                                            move |_| draft.set(draft_of(preset))
                                        })
                                        .child(preset_label_of(preset))
                                }),
                            ))
                            .child(
                                div()
                                    .look(Look::new().flex().items_center().gap_2())
                                    .child(
                                        Button::new()
                                            .r#type("button")
                                            .variant(ButtonVariant::Ghost)
                                            .size(ButtonSize::Sm)
                                            .on_click(clear)
                                            .child("Clear"),
                                    )
                                    .child(PopoverClose::new().look(cancel_look).child("Cancel"))
                                    .child(
                                        Button::new()
                                            .r#type("submit")
                                            .size(ButtonSize::Sm)
                                            .child("Save"),
                                    ),
                            ),
                    )),
            )
    }
}
