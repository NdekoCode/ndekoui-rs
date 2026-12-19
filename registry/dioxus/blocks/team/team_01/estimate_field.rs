//! A value you can change in place: Enter saves, clicking away keeps what
//! was typed, Escape puts the saved value back.

use dioxus::prelude::*;
use ndekoui_dioxus::cn;
use ndekoui_dioxus::icons::{PencilIcon, PlusIcon};
use ndekoui_dioxus::use_id;

use crate::components::lib::recipes::ControlSize;
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant, button_variants};
use crate::components::ui::input::Input;
use crate::components::ui::popover::{
    InitialFocusTarget, InteractionType, OpenChangeReason, Popover, PopoverClose, PopoverContent,
    PopoverTrigger,
};

use super::member_parts::{DurationFigure, format_duration};

const VALUE_FIELD: &str = "group/estimate inline-flex h-6 cursor-pointer items-center gap-1.5 rounded-md px-2 text-[13px] font-medium tabular-nums outline-none hairline-border border-dashed border-foreground/20 transition-[border-color,background-color] duration-150 hover:border-foreground/35 active:bg-foreground/5 data-popup-open:border-solid data-popup-open:border-foreground/30 focus-visible:ring-[3px] focus-visible:ring-ring/25";

const PRESETS: [u32; 5] = [30, 60, 120, 240, 480];

const MAX_HOURS: u32 = 99;

const MINUTES_PER_HOUR: u32 = 60;

/// The hours and minutes as typed.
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

/// The leading whole number of `text`, as `parseInt` reads it, or 0.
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

fn trigger_class_of(has_estimate: bool) -> String {
    if has_estimate {
        return cn(&[VALUE_FIELD]);
    }
    cn(&[VALUE_FIELD, "text-muted-foreground"])
}

/// A value you can change in place: Enter saves, clicking away keeps what
/// was typed, Escape puts the saved value back.
#[component]
pub fn EstimateField(
    minutes: u32,
    task_number: &'static str,
    on_change: EventHandler<u32>,
) -> Element {
    let mut is_open = use_signal(|| false);
    let mut draft = use_signal(|| draft_of(minutes));
    let hours_id = use_id();
    let minutes_id = use_id();
    let has_estimate = minutes > 0;
    let duration = format_duration(minutes);
    let trigger_label = format!("Estimate of {task_number}: {duration}. Edit");
    let trigger_class = trigger_class_of(has_estimate);
    let ghost_look = button_variants(ButtonVariant::Ghost, ButtonSize::Sm);
    let cancel_class = cn(&[&ghost_look, "ml-auto"]);
    let typed = draft();
    let change_open = move |(next_open, reason): (bool, OpenChangeReason)| {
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
    };
    // The hours field takes the focus as the popover opens, as `autoFocus`
    // does, whatever opened it.
    let focus_target = hours_id.clone();
    let focus_hours = use_callback(move |_: Option<InteractionType>| {
        let target_id = focus_target.clone();
        InitialFocusTarget::Element(target_id)
    });
    let save = move |event: FormEvent| {
        event.prevent_default();
        let saved = minutes_of(&draft.peek());
        on_change.call(saved);
        is_open.set(false);
    };
    let clear = move |_| {
        on_change.call(0);
        is_open.set(false);
    };
    rsx! {
        Popover { open: is_open(), on_open_change: change_open,
            PopoverTrigger { aria_label: trigger_label, class: trigger_class,
                if has_estimate {
                    DurationFigure { minutes }
                    PencilIcon { class: "text-muted-foreground size-3" }
                } else {
                    PlusIcon { class: "size-3" }
                    "Estimate"
                }
            }
            PopoverContent { class: "w-64 p-3", initial_focus: focus_hours,
                form { onsubmit: save, class: "flex flex-col gap-3",
                    p { class: "text-muted-foreground text-xs font-medium",
                        "Estimate of {task_number}"
                    }
                    div { class: "flex items-center gap-2",
                        label { r#for: hours_id.clone(), class: "sr-only", "Hours" }
                        Input {
                            id: hours_id.clone(),
                            r#type: "number",
                            inputmode: "numeric",
                            min: "0",
                            max: "99",
                            size: ControlSize::Sm,
                            value: typed.hours.clone(),
                            on_value_change: move |text: String| draft.write().hours = text,
                            class: "w-16 tabular-nums",
                        }
                        span { class: "text-muted-foreground text-xs", "h" }
                        label { r#for: minutes_id.clone(), class: "sr-only", "Minutes" }
                        Input {
                            id: minutes_id.clone(),
                            r#type: "number",
                            inputmode: "numeric",
                            min: "0",
                            max: "59",
                            step: "5",
                            size: ControlSize::Sm,
                            value: typed.minutes.clone(),
                            on_value_change: move |text: String| draft.write().minutes = text,
                            class: "w-16 tabular-nums",
                        }
                        span { class: "text-muted-foreground text-xs", "m" }
                    }
                    div { class: "flex flex-wrap gap-1",
                        for preset in PRESETS {
                            Button {
                                key: "{preset}",
                                r#type: "button",
                                variant: ButtonVariant::Secondary,
                                size: ButtonSize::Sm,
                                onclick: move |_| draft.set(draft_of(preset)),
                                class: "tabular-nums",
                                "{preset_label_of(preset)}"
                            }
                        }
                    }
                    div { class: "flex items-center gap-2",
                        Button {
                            r#type: "button",
                            variant: ButtonVariant::Ghost,
                            size: ButtonSize::Sm,
                            onclick: clear,
                            "Clear"
                        }
                        PopoverClose { class: cancel_class, "Cancel" }
                        Button { r#type: "submit", size: ButtonSize::Sm, "Save" }
                    }
                }
            }
        }
    }
}
