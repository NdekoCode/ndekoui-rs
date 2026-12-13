use leptos::prelude::*;
use ndekoui_leptos::cn;
use ndekoui_leptos::day_picker::{DayPickerMode, DaySelection, format_long_date};
use ndekoui_leptos::icons::CalendarIcon;
use ndekoui_leptos::use_id;

use super::parts::animated_calendar::AnimatedCalendar;
use super::parts::clock::clock_today;
use super::parts::swap_text::SwapText;
use crate::components::lib::recipes::{CONTROL_RECIPE, ControlSize};
use crate::components::ui::label::Label;
use crate::components::ui::popover::{Align, Popover, PopoverContent, PopoverTrigger};

const FIELD: &str = "flex w-full max-w-xs flex-col gap-1.5";

const TRIGGER_LOOK: &str = "group flex cursor-pointer items-center justify-between gap-2 text-left data-popup-open:border-foreground/30";

const EMPTY_LABEL: &str = "Pick a date";

const EMPTY_TONE: &str = "text-muted-foreground/75";

const ICON: &str =
    "text-muted-foreground group-hover:text-foreground size-4 shrink-0 transition-colors";

fn trigger_class() -> String {
    let size = ControlSize::Default.class();
    cn(&[CONTROL_RECIPE, size, TRIGGER_LOOK])
}

fn is_empty_of(selection: &DaySelection) -> bool {
    let has_date = matches!(selection, DaySelection::Single(Some(_)));
    !has_date
}

/// The date picked, as date-fns' `PPP` writes it: `November 20th, 2026`.
fn date_label_of(selection: &DaySelection) -> String {
    let DaySelection::Single(Some(date)) = selection else {
        return EMPTY_LABEL.to_string();
    };
    format_long_date(*date)
}

fn empty_tone_of(is_empty: bool) -> &'static str {
    if is_empty {
        return EMPTY_TONE;
    }
    ""
}

/// A field that opens a month to pick one date; its label swaps to the
/// date picked.
#[component]
pub fn CalendarDatePicker27() -> impl IntoView {
    let id = use_id();
    let today = clock_today();
    let date = RwSignal::new(DaySelection::Single(None));
    let label = Signal::derive(move || date.with(date_label_of));
    let label_tone = Signal::derive(move || {
        let is_empty = date.with(is_empty_of);
        let tone = empty_tone_of(is_empty);
        tone.to_string()
    });
    let trigger = trigger_class();

    view! {
        <div class=FIELD>
            <Label attr:r#for=id.clone()>"Date picker"</Label>
            <Popover>
                <PopoverTrigger id=id class=trigger>
                    <SwapText text=label class=label_tone />
                    <CalendarIcon class=ICON />
                </PopoverTrigger>
                <PopoverContent class="w-auto p-2" align=Align::Start>
                    <AnimatedCalendar
                        today=today
                        mode=DayPickerMode::Single
                        selected=date
                        on_select=move |next| date.set(next)
                    />
                </PopoverContent>
            </Popover>
        </div>
    }
}
