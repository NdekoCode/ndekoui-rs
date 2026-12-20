//! A value you can change in place: Enter saves, clicking away keeps what
//! was typed, Escape puts the saved value back.

use leptos::ev;
use leptos::html;
use leptos::prelude::*;
use ndekoui_leptos::cn;
use ndekoui_leptos::icons::{PencilIcon, PlusIcon};
use ndekoui_leptos::use_id;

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
    #[prop(into)] minutes: Signal<u32>,
    task_number: &'static str,
    on_change: Callback<u32>,
) -> impl IntoView {
    let is_open = RwSignal::new(false);
    let draft = RwSignal::new(draft_of(minutes.get_untracked()));
    let hours_ref = NodeRef::<html::Input>::new();
    let hours_id = StoredValue::new(use_id());
    let minutes_id = StoredValue::new(use_id());
    let has_estimate = Signal::derive(move || minutes.get() > 0);
    let trigger_label = move || {
        let duration = format_duration(minutes.get());
        format!("Estimate of {task_number}: {duration}. Edit")
    };
    let trigger_class = Signal::derive(move || trigger_class_of(has_estimate.get()));
    let ghost_look = button_variants(ButtonVariant::Ghost, ButtonSize::Sm);
    let cancel_class = StoredValue::new(cn(&[&ghost_look, "ml-auto"]));
    let hours_value = Signal::derive(move || draft.with(|typed| typed.hours.clone()));
    let minutes_value = Signal::derive(move || draft.with(|typed| typed.minutes.clone()));
    let change_open = Callback::new(move |(next_open, reason): (bool, OpenChangeReason)| {
        if next_open {
            draft.set(draft_of(minutes.get_untracked()));
            is_open.set(true);
            return;
        }
        let keeps_draft = reason == OpenChangeReason::OutsidePress;
        if keeps_draft {
            let typed = draft.with_untracked(minutes_of);
            on_change.run(typed);
        }
        is_open.set(false);
    });
    // The hours field takes the focus as the popover opens, as `autoFocus`
    // does, whatever opened it.
    let focus_hours = Callback::new(move |_: Option<InteractionType>| {
        let Some(field) = hours_ref.get_untracked() else {
            return InitialFocusTarget::FirstTabbable;
        };
        InitialFocusTarget::Element(field.into())
    });
    let change_hours = Callback::new(move |text: String| {
        draft.update(|typed| typed.hours = text);
    });
    let change_minutes = Callback::new(move |text: String| {
        draft.update(|typed| typed.minutes = text);
    });
    let save = move |event: ev::SubmitEvent| {
        event.prevent_default();
        let typed = draft.with_untracked(minutes_of);
        on_change.run(typed);
        is_open.set(false);
    };
    let clear = move |_: ev::MouseEvent| {
        on_change.run(0);
        is_open.set(false);
    };
    let preset_of = move |preset: u32| {
        let pick_preset = move |_: ev::MouseEvent| draft.set(draft_of(preset));
        view! {
            <Button
                r#type="button"
                variant=ButtonVariant::Secondary
                size=ButtonSize::Sm
                on_click=pick_preset
                class="tabular-nums"
            >
                {preset_label_of(preset)}
            </Button>
        }
    };
    let presets = move || {
        let presets = PRESETS.into_iter().map(preset_of);
        presets.collect_view()
    };
    let empty_face = || {
        view! {
            <PlusIcon class="size-3" />
            "Estimate"
        }
    };
    view! {
        <Popover open=is_open on_open_change=change_open>
            <PopoverTrigger attr:aria-label=trigger_label class=trigger_class>
                <Show when=move || has_estimate.get() fallback=empty_face>
                    <DurationFigure minutes=minutes />
                    <PencilIcon class="text-muted-foreground size-3" />
                </Show>
            </PopoverTrigger>
            <PopoverContent class="w-64 p-3" initial_focus=focus_hours>
                <form on:submit=save class="flex flex-col gap-3">
                    <p class="text-muted-foreground text-xs font-medium">
                        {format!("Estimate of {task_number}")}
                    </p>
                    <div class="flex items-center gap-2">
                        <label for=hours_id.get_value() class="sr-only">
                            "Hours"
                        </label>
                        <Input
                            id=hours_id.get_value()
                            node_ref=hours_ref
                            attr:r#type="number"
                            attr:inputmode="numeric"
                            attr:min="0"
                            attr:max="99"
                            size=ControlSize::Sm
                            value=hours_value
                            on_value_change=change_hours
                            class="w-16 tabular-nums"
                        />
                        <span class="text-muted-foreground text-xs">"h"</span>
                        <label for=minutes_id.get_value() class="sr-only">
                            "Minutes"
                        </label>
                        <Input
                            id=minutes_id.get_value()
                            attr:r#type="number"
                            attr:inputmode="numeric"
                            attr:min="0"
                            attr:max="59"
                            attr:step="5"
                            size=ControlSize::Sm
                            value=minutes_value
                            on_value_change=change_minutes
                            class="w-16 tabular-nums"
                        />
                        <span class="text-muted-foreground text-xs">"m"</span>
                    </div>
                    <div class="flex flex-wrap gap-1">{presets}</div>
                    <div class="flex items-center gap-2">
                        <Button
                            r#type="button"
                            variant=ButtonVariant::Ghost
                            size=ButtonSize::Sm
                            on_click=clear
                        >
                            "Clear"
                        </Button>
                        <PopoverClose class=cancel_class.get_value()>"Cancel"</PopoverClose>
                        <Button r#type="submit" size=ButtonSize::Sm>
                            "Save"
                        </Button>
                    </div>
                </form>
            </PopoverContent>
        </Popover>
    }
}
