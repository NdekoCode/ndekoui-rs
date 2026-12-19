use leptos::prelude::*;
use ndekoui_leptos::aria_date_field::Label;
use ndekoui_leptos::aria_date_picker::{Button, DateRangePicker, Dialog, Group, Popover};
use ndekoui_leptos::cn;
use ndekoui_leptos::icons::CalendarIcon;

use crate::components::ui::calendar_rac::RangeCalendar;
use crate::components::ui::datefield_rac::{DATE_INPUT_STYLE, DateInput};
use crate::components::ui::label::LABEL_RECIPE;

const CALENDAR_BUTTON: &str = "text-muted-foreground data-hovered:bg-foreground/5 data-hovered:text-foreground data-focus-visible:ring-ring/25 absolute inset-y-0 end-1 z-10 my-auto flex size-6 items-center justify-center rounded-md outline-none transition-[color,background-color,box-shadow] data-focus-visible:ring-[3px]";

const POPOVER: &str = "surface-raised z-50 origin-(--trigger-anchor-point) rounded-xl p-2 outline-none transition-[opacity,scale] duration-150 ease-(--ease-out-strong) data-entering:scale-95 data-entering:opacity-0 data-exiting:scale-95 data-exiting:opacity-0 data-exiting:duration-100";

/// A range of days, its two ends typed in one field or picked in a range
/// calendar that opens from the button inside it.
#[component]
pub fn Input42() -> impl IntoView {
    let group = cn(&[DATE_INPUT_STYLE, "pe-8"]);
    view! {
        <DateRangePicker class="flex w-full max-w-xs flex-col gap-1.5">
            <Label class=LABEL_RECIPE>"Trip dates"</Label>
            <Group class=group>
                <DateInput field_slot="start" unstyled=true />
                <span aria-hidden="true" class="text-muted-foreground/75 px-1.5">
                    "–"
                </span>
                <DateInput field_slot="end" unstyled=true />
                <Button class=CALENDAR_BUTTON>
                    <CalendarIcon class="size-4" />
                </Button>
            </Group>
            <Popover class=POPOVER offset=6.0>
                <Dialog class="max-h-[inherit] overflow-auto outline-none">
                    <RangeCalendar />
                </Dialog>
            </Popover>
        </DateRangePicker>
    }
}
