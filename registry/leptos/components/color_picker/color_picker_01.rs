use leptos::prelude::*;
use ndekoui_leptos::cn;
use ndekoui_leptos::icons::ChevronDownIcon;

use crate::components::ui::color_picker::{Color, ColorPicker};
use crate::components::ui::popover::{Popover, PopoverContent, PopoverTrigger};

use super::parts::surface::{CHIP, fill_style_of, owned};

const SWATCHES: [&str; 7] = [
    "#4F46E5", "#0E7490", "#15803D", "#B45309", "#BE123C", "#7E22CE", "#475569",
];

const FIELD: &str = "bg-card hairline-ring ring-foreground/12 hover:bg-foreground/[0.02] focus-visible:ring-ring/30 flex h-9 w-full cursor-pointer items-center gap-2.5 rounded-md px-2.5 text-left text-sm shadow-[0_1px_2px_rgb(0_0_0/0.05)] outline-none transition-[background-color,box-shadow] duration-150 focus-visible:ring-[3px]";

fn first_color() -> Color {
    Color::from_rgb(79, 70, 229)
}

#[component]
pub fn ColorPicker01() -> impl IntoView {
    let color = RwSignal::new(first_color());
    view! {
        <div class="flex w-full max-w-xs flex-col gap-1.5">
            <span id="label-color" class="text-[13px] font-medium">
                "Label color"
            </span>
            <Popover>
                <PopoverTrigger class=FIELD attr:aria-labelledby="label-color label-color-value">
                    <span
                        class=cn(&[CHIP, "size-5"])
                        style=move || fill_style_of(color.get())
                    ></span>
                    <span id="label-color-value" class="flex-1 truncate tabular-nums">
                        {move || color.get().hex()}
                    </span>
                    <ChevronDownIcon class="text-muted-foreground size-4" />
                </PopoverTrigger>
                <PopoverContent class="w-72 p-3">
                    <ColorPicker
                        value=color
                        on_value_change=move |next: Color| color.set(next)
                        swatches=Signal::stored(owned(&SWATCHES))
                        show_alpha=false
                    />
                </PopoverContent>
            </Popover>
            <p class="text-muted-foreground text-xs">
                "Used on the calendar and in the sidebar."
            </p>
        </div>
    }
}
